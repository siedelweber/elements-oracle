//! Consistency checking before lineage admission (´sig:lwcheck:call´).

use core::ptr;
use elements_witness_types::BlockHash;

use super::values::{
    Applicability, CoverageRow, Premise, RealizationVerifier, WarrantNativeTypes, WarrantRequest,
};
use crate::predicates;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubjectField {
    Source,
    NativeRules,
    Recipe,
    Program,
    Genesis,
    Configuration,
    Constants,
    Applicability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WarrantRefused {
    DuplicateClaim(Premise),
    ContradictorySubject(SubjectField),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WarrantNeed {
    MissingClaim(Premise),
    MissingCoverage(usize),
    PolicyAdmission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WarrantOutcome {
    Refused(WarrantRefused),
    Need(WarrantNeed),
}

pub struct WarrantAnswer<'r, 'a, N: WarrantNativeTypes> {
    request: &'r WarrantRequest<'a, N>,
    outcome: WarrantOutcome,
}

impl<'r, 'a, N: WarrantNativeTypes> WarrantAnswer<'r, 'a, N> {
    pub const fn request(&self) -> &'r WarrantRequest<'a, N> {
        self.request
    }
    pub const fn outcome(&self) -> WarrantOutcome {
        self.outcome
    }
}

fn same_answer_grounds<N: WarrantNativeTypes>(
    answer: &WarrantAnswer<'_, '_, N>,
    checked: &WarrantRequest<'_, N>,
) -> bool {
    ptr::eq(answer.request, checked)
}

fn make_answer<'r, 'a, N: WarrantNativeTypes>(
    checked: &'r WarrantRequest<'a, N>,
    retained: &'r WarrantRequest<'a, N>,
    outcome: WarrantOutcome,
) -> WarrantAnswer<'r, 'a, N> {
    let answer = WarrantAnswer {
        request: retained,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_answer_grounds(&answer, checked));
    answer
}

fn hash_eq(left: &BlockHash, right: &BlockHash) -> bool {
    predicates::compare_role(left.as_bytes(), right.as_bytes())
}

fn same_coverage<N: WarrantNativeTypes>(
    required: &CoverageRow<'_, N>,
    actual: &CoverageRow<'_, N>,
) -> bool {
    N::same_form(required.form, actual.form)
        && N::same_native_rules(required.active_native_rules, actual.active_native_rules)
        && N::same_constructor_bounds(required.constructor_bounds, actual.constructor_bounds)
}

pub fn check_realization_use<'r, 'a, N: RealizationVerifier>(
    request: &'r WarrantRequest<'a, N>,
    _verifier: &mut N,
) -> WarrantAnswer<'r, 'a, N> {
    // (´sig:lwcheck:call´) Complete borrowed scans have no grant or heap result buffer.
    let outcome = check_inner(request);
    make_answer(request, request, outcome)
}

fn check_inner<N: WarrantNativeTypes>(request: &WarrantRequest<'_, N>) -> WarrantOutcome {
    // (´alg:lwcheck:check´) Duplicate claims precede identity and subject comparison.
    let account = request.account;
    let subject = request.subject;
    for (index, claim) in account.claims.iter().enumerate() {
        if account.claims[..index]
            .iter()
            .any(|earlier| earlier.premise == claim.premise)
        {
            return WarrantOutcome::Refused(WarrantRefused::DuplicateClaim(claim.premise));
        }
    }
    let actual = &account.identity;
    let expected = &subject.expected;
    if !N::same_source(actual.source, expected.source) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(SubjectField::Source));
    }
    if !N::same_native_rules(actual.native_rules, expected.native_rules) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::NativeRules,
        ));
    }
    if !N::same_recipe(actual.recipe, expected.recipe) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(SubjectField::Recipe));
    }
    if !N::same_program(actual.program, expected.program) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Program,
        ));
    }
    let actual = &account.subject;
    let expected = &subject.subject;
    if !hash_eq(&actual.genesis, &expected.genesis) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Genesis,
        ));
    }
    if !N::same_configuration(actual.configuration, expected.configuration) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Configuration,
        ));
    }
    if !N::same_constants(actual.constants, expected.constants) {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Constants,
        ));
    }
    let applicable = match (&actual.applicability, &expected.applicability) {
        (
            Applicability::SelectedBranch { good: left },
            Applicability::SelectedBranch { good: right },
        ) => hash_eq(left, right),
        (
            Applicability::ConfiguredRule { domain: left },
            Applicability::ConfiguredRule { domain: right },
        ) => N::same_rule_domain(*left, *right),
        _ => false,
    };
    if !applicable {
        return WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Applicability,
        ));
    }
    for required in subject.required_premises {
        if !account
            .claims
            .iter()
            .any(|claim| claim.premise == *required)
        {
            return WarrantOutcome::Need(WarrantNeed::MissingClaim(*required));
        }
    }
    for (index, required) in subject.required_coverage.rows.iter().enumerate() {
        if !account
            .coverage
            .rows
            .iter()
            .any(|actual| same_coverage(required, actual))
        {
            return WarrantOutcome::Need(WarrantNeed::MissingCoverage(index));
        }
    }
    WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
}

#[cfg(test)]
mod tests;
