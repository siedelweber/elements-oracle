//! Metered consistency checking before lineage admission (´sig:lwcheck:call´).

use core::mem::size_of;
use core::ptr;
use elements_witness_types::BlockHash;

use super::values::{
    Applicability, CoverageRow, Premise, RealizationVerifier, WarrantNativeTypes, WarrantRequest,
};
use crate::border::{Dimension, LocalBudget, LocalCeilings, LocalUsage, MeterFault};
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
pub enum EqualityRole {
    Source,
    NativeRules,
    Recipe,
    Program,
    Configuration,
    Constants,
    RuleDomain,
    Form,
    ConstructorBounds,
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
    EqualityBound(EqualityRole),
    PolicyAdmission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChargeReason {
    Exhausted,
    Unrepresentable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WarrantOutcome {
    Refused(WarrantRefused),
    Need(WarrantNeed),
    AllowanceSpent {
        dimension: Dimension,
        reason: ChargeReason,
    },
}

pub struct WarrantAnswer<'r, 'a, N: WarrantNativeTypes> {
    request: &'r WarrantRequest<'a, N>,
    usage: LocalUsage,
    outcome: WarrantOutcome,
}

impl<'r, 'a, N: WarrantNativeTypes> WarrantAnswer<'r, 'a, N> {
    pub const fn request(&self) -> &'r WarrantRequest<'a, N> {
        self.request
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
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
    usage: LocalUsage,
    outcome: WarrantOutcome,
) -> WarrantAnswer<'r, 'a, N> {
    let answer = WarrantAnswer {
        request: retained,
        usage,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_answer_grounds(&answer, checked));
    answer
}

enum Failure {
    Refused(WarrantRefused),
    Need(WarrantNeed),
    Meter(MeterFault),
}

impl From<MeterFault> for Failure {
    fn from(value: MeterFault) -> Self {
        Self::Meter(value)
    }
}

fn metered(outcome: MeterFault) -> WarrantOutcome {
    match outcome {
        MeterFault::Exhausted(dimension) => WarrantOutcome::AllowanceSpent {
            dimension,
            reason: ChargeReason::Exhausted,
        },
        MeterFault::Unrepresentable(dimension) => WarrantOutcome::AllowanceSpent {
            dimension,
            reason: ChargeReason::Unrepresentable,
        },
    }
}

fn checked_add(left: usize, right: usize, dimension: Dimension) -> Result<usize, MeterFault> {
    left.checked_add(right)
        .ok_or(MeterFault::Unrepresentable(dimension))
}

// Request and answer descriptors, account and subject views, the account
// meter, one coverage row, one claim descriptor, two hashes and fixed scan
// locals fit below this sum plus a 512-byte call-frame margin
// (´alg:lwcheck:account´).
fn stack_bound<N: WarrantNativeTypes>() -> Result<usize, MeterFault> {
    let sizes = [
        size_of::<WarrantRequest<'_, N>>(),
        size_of::<WarrantAnswer<'_, '_, N>>(),
        size_of::<super::values::RealizationAccount<'_, N>>(),
        size_of::<super::values::RelianceSubject<'_, N>>(),
        size_of::<super::values::ClaimBasis<'_, N>>(),
        size_of::<CoverageRow<'_, N>>(),
        size_of::<LocalBudget>(),
        size_of::<BlockHash>() * 2,
        512,
    ];
    sizes.into_iter().try_fold(0usize, |total, size| {
        checked_add(total, size, Dimension::TemporaryBytes)
    })
}

pub fn check_realization_use<'r, 'a, N: RealizationVerifier>(
    request: &'r WarrantRequest<'a, N>,
    verifier: &mut N,
    ceilings: LocalCeilings,
) -> WarrantAnswer<'r, 'a, N> {
    let mut budget = LocalBudget::new(ceilings);
    check_realization_use_with_budget(request, verifier, &mut budget)
}

pub(crate) fn check_realization_use_with_budget<'r, 'a, N: RealizationVerifier>(
    request: &'r WarrantRequest<'a, N>,
    _verifier: &mut N,
    budget: &mut LocalBudget,
) -> WarrantAnswer<'r, 'a, N> {
    let outcome = match stack_bound::<N>().and_then(|bound| {
        budget.reserve_temp(bound)?;
        let result = check_inner(request, budget);
        budget.release_temp(bound);
        Ok(result)
    }) {
        Ok(Ok(need)) => WarrantOutcome::Need(need),
        Ok(Err(Failure::Refused(reason))) => WarrantOutcome::Refused(reason),
        Ok(Err(Failure::Need(reason))) => WarrantOutcome::Need(reason),
        Ok(Err(Failure::Meter(fault))) | Err(fault) => metered(fault),
    };
    make_answer(request, request, budget.usage(), outcome)
}

fn bounded_eq<T>(
    left: &T,
    right: &T,
    role: EqualityRole,
    bound: Option<usize>,
    same: impl FnOnce(&T, &T) -> bool,
    budget: &mut LocalBudget,
) -> Result<bool, Failure> {
    let bound = bound.ok_or(Failure::Need(WarrantNeed::EqualityBound(role)))?;
    budget.reserve_work(bound)?;
    Ok(same(left, right))
}

fn hash_eq(left: &BlockHash, right: &BlockHash, budget: &mut LocalBudget) -> Result<bool, Failure> {
    budget.input(64)?;
    budget.reserve_work(1)?;
    Ok(predicates::compare_role(
        left.as_bytes(),
        right.as_bytes(),
        budget,
    )?)
}

fn same_coverage<N: WarrantNativeTypes>(
    required: &CoverageRow<'_, N>,
    actual: &CoverageRow<'_, N>,
    budget: &mut LocalBudget,
) -> Result<bool, Failure> {
    budget.reserve_work(1)?;
    if !bounded_eq(
        required.form,
        actual.form,
        EqualityRole::Form,
        N::form_equality_work_bound(),
        N::same_form,
        budget,
    )? {
        return Ok(false);
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        required.active_native_rules,
        actual.active_native_rules,
        EqualityRole::NativeRules,
        N::native_rules_equality_work_bound(),
        N::same_native_rules,
        budget,
    )? {
        return Ok(false);
    }
    budget.reserve_work(1)?;
    bounded_eq(
        required.constructor_bounds,
        actual.constructor_bounds,
        EqualityRole::ConstructorBounds,
        N::constructor_bounds_equality_work_bound(),
        N::same_constructor_bounds,
        budget,
    )
}

fn check_inner<N: WarrantNativeTypes>(
    request: &WarrantRequest<'_, N>,
    budget: &mut LocalBudget,
) -> Result<WarrantNeed, Failure> {
    let account = request.account;
    let subject = request.subject;

    for (index, claim) in account.claims.iter().enumerate() {
        budget.reserve_work(1)?;
        budget.input(1)?;
        for earlier in &account.claims[..index] {
            budget.reserve_work(2)?;
            if claim.premise == earlier.premise {
                return Err(Failure::Refused(WarrantRefused::DuplicateClaim(
                    claim.premise,
                )));
            }
        }
    }

    let actual = &account.identity;
    let expected = &subject.expected;
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.source,
        expected.source,
        EqualityRole::Source,
        N::source_equality_work_bound(),
        N::same_source,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Source,
        )));
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.native_rules,
        expected.native_rules,
        EqualityRole::NativeRules,
        N::native_rules_equality_work_bound(),
        N::same_native_rules,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::NativeRules,
        )));
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.recipe,
        expected.recipe,
        EqualityRole::Recipe,
        N::recipe_equality_work_bound(),
        N::same_recipe,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Recipe,
        )));
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.program,
        expected.program,
        EqualityRole::Program,
        N::program_equality_work_bound(),
        N::same_program,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Program,
        )));
    }

    let actual = &account.subject;
    let expected = &subject.subject;
    if !hash_eq(&actual.genesis, &expected.genesis, budget)? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Genesis,
        )));
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.configuration,
        expected.configuration,
        EqualityRole::Configuration,
        N::configuration_equality_work_bound(),
        N::same_configuration,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Configuration,
        )));
    }
    budget.reserve_work(1)?;
    if !bounded_eq(
        actual.constants,
        expected.constants,
        EqualityRole::Constants,
        N::constants_equality_work_bound(),
        N::same_constants,
        budget,
    )? {
        return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Constants,
        )));
    }
    budget.reserve_work(1)?;
    budget.input(2)?;
    match (&actual.applicability, &expected.applicability) {
        (
            Applicability::SelectedBranch { good: left },
            Applicability::SelectedBranch { good: right },
        ) => {
            if !hash_eq(left, right, budget)? {
                return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
                    SubjectField::Applicability,
                )));
            }
        }
        (
            Applicability::ConfiguredRule { domain: left },
            Applicability::ConfiguredRule { domain: right },
        ) => {
            if !bounded_eq(
                *left,
                *right,
                EqualityRole::RuleDomain,
                N::rule_domain_equality_work_bound(),
                N::same_rule_domain,
                budget,
            )? {
                return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
                    SubjectField::Applicability,
                )));
            }
        }
        _ => {
            return Err(Failure::Refused(WarrantRefused::ContradictorySubject(
                SubjectField::Applicability,
            )));
        }
    }

    for required in subject.required_premises {
        budget.reserve_work(1)?;
        budget.input(1)?;
        let mut found = false;
        for claim in account.claims {
            budget.reserve_work(2)?;
            if claim.premise == *required {
                found = true;
                break;
            }
        }
        if !found {
            return Err(Failure::Need(WarrantNeed::MissingClaim(*required)));
        }
    }

    for (index, required) in subject.required_coverage.rows.iter().enumerate() {
        budget.reserve_work(1)?;
        let mut found = false;
        for actual in account.coverage.rows {
            budget.reserve_work(1)?;
            if same_coverage(required, actual, budget)? {
                found = true;
                break;
            }
        }
        if !found {
            return Err(Failure::Need(WarrantNeed::MissingCoverage(index)));
        }
    }
    Ok(WarrantNeed::PolicyAdmission)
}

#[cfg(test)]
mod tests;
