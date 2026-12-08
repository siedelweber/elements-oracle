//! Conditional lineage component checking (´sig:lccheck:call´).

use core::cmp::Ordering;
use core::ptr;
use elements_oracle::border::{Applicability, WarrantAnswer, WarrantOutcome, WarrantRefused};
use elements_witness_types::{BlockHash, NativeAsset};

use crate::amounts::{self, AmountFault, AmountRow, AmountRows, FeeRow, FeeRows};

use super::port::{
    LineageInputCredit, LineageInputRole, LineageOutputRole, LineageProducerAdmission,
    LineageProducerPort, LineageReport,
};
use super::values::{
    InputIntent, InputRole, LineageNativeTypes, LineageOperation, SuppliedLineageView,
    SurroundingForm,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageIntentField {
    SelectedAsset,
    Deposit,
    Constants,
    Cardinality,
    DuplicateInput,
    Destination,
    Context,
    Applicability,
    InputRole(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageReportField {
    Context,
    Placement,
    Funding,
    Candidate,
    Basis,
    SurroundingIntent,
    Input(usize),
    InputIndex(u64),
    Issuance(usize),
    Output(u64),
    Successor,
    Change(u64),
    Surplus(u64),
    Fee,
    Balance(NativeAsset),
    Binding(usize),
}

/// Subject of an unsupported supplied spending form (´judg:lcvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnsupportedFormSubject {
    EnclosingOperation(SurroundingForm),
    PublicInput(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageRefused {
    InvalidIntent(LineageIntentField),
    DuplicateInput,
    InconsistentReport(LineageReportField),
    WarrantRefused(WarrantRefused),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// A role named by a local inability (´judg:lcvalues:answers´).
pub enum LineageRole {
    Context,
    Placement,
    Funding,
    Candidate,
    Basis,
    RequestedConstants,
    Configuration,
    Applicability,
    SurroundingIntent,
    Constants,
    Input,
    RuleDomain,
    SpendIntent,
    Program,
    Birth,
    Branch,
    Availability,
    PrivateBinding,
    Binding,
    Destination,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageNeed {
    MissingOperand(LineageRole),
    UnsupportedSurroundingForm(UnsupportedFormSubject),
    InsufficientFunds(NativeAsset),
    Capability(LineageRole),
}

pub struct ValidatedLineageIntent<'v, 'a, N: LineageNativeTypes> {
    view: &'v SuppliedLineageView<'a, N>,
}

impl<'v, 'a, N: LineageNativeTypes> ValidatedLineageIntent<'v, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedLineageView<'a, N> {
        self.view
    }
}

enum Failure {
    Refused(LineageRefused),
    Need(LineageNeed),
}

impl From<LineageNeed> for Failure {
    fn from(value: LineageNeed) -> Self {
        Self::Need(value)
    }
}

fn invalid(field: LineageIntentField) -> Failure {
    Failure::Refused(LineageRefused::InvalidIntent(field))
}

fn inconsistent(field: LineageReportField) -> Failure {
    Failure::Refused(LineageRefused::InconsistentReport(field))
}

pub struct CheckedLineageComponent<'v, 'w, 'r, 'a, N: LineageNativeTypes> {
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    report: &'r LineageReport<'r, N>,
    admission: LineageProducerAdmission<'r, N::ProducerAdmission>,
}

impl<'v, 'w, 'r, 'a, N: LineageNativeTypes> CheckedLineageComponent<'v, 'w, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedLineageView<'a, N> {
        self.view
    }
    pub const fn warrant(&self) -> &'w WarrantAnswer<'w, 'a, N> {
        self.warrant
    }
    pub const fn report(&self) -> &'r LineageReport<'r, N> {
        self.report
    }
    pub const fn candidate(&self) -> &'r N::Candidate {
        self.report.candidate
    }
    pub const fn basis(&self) -> &'r N::Basis {
        self.report.basis
    }
    pub const fn is_admitted(&self) -> bool {
        self.admission.is_admitted()
    }
}

fn same_component_grounds<N: LineageNativeTypes>(
    checked: &CheckedLineageComponent<'_, '_, '_, '_, N>,
    view: &SuppliedLineageView<'_, N>,
    warrant: &WarrantAnswer<'_, '_, N>,
    report: &LineageReport<'_, N>,
) -> bool {
    ptr::eq(checked.view, view)
        && ptr::eq(checked.warrant, warrant)
        && ptr::eq(checked.report, report)
}

fn make_checked_component<'v, 'w, 'r, 'a, N: LineageNativeTypes>(
    expected_view: &'v SuppliedLineageView<'a, N>,
    retained_view: &'v SuppliedLineageView<'a, N>,
    expected_warrant: &'w WarrantAnswer<'w, 'a, N>,
    retained_warrant: &'w WarrantAnswer<'w, 'a, N>,
    expected_report: &'r LineageReport<'r, N>,
    retained_report: &'r LineageReport<'r, N>,
) -> CheckedLineageComponent<'v, 'w, 'r, 'a, N> {
    let checked = CheckedLineageComponent {
        view: retained_view,
        warrant: retained_warrant,
        report: retained_report,
        admission: LineageProducerAdmission::unadmitted(),
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_component_grounds(
        &checked,
        expected_view,
        expected_warrant,
        expected_report
    ));
    checked
}

pub enum LineageComponentOutcome<'v, 'w, 'r, 'a, N: LineageNativeTypes> {
    ComponentChecked(CheckedLineageComponent<'v, 'w, 'r, 'a, N>),
    ComponentRefused(LineageRefused),
    ComponentNeed(LineageNeed),
}

pub struct LineageComponentAnswer<'v, 'w, 'r, 'a, N: LineageNativeTypes> {
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    outcome: LineageComponentOutcome<'v, 'w, 'r, 'a, N>,
}

impl<'v, 'w, 'r, 'a, N: LineageNativeTypes> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedLineageView<'a, N> {
        self.view
    }
    pub const fn warrant(&self) -> &'w WarrantAnswer<'w, 'a, N> {
        self.warrant
    }
    pub const fn outcome(&self) -> &LineageComponentOutcome<'v, 'w, 'r, 'a, N> {
        &self.outcome
    }
}

fn same_answer_grounds<N: LineageNativeTypes>(
    answer: &LineageComponentAnswer<'_, '_, '_, '_, N>,
    view: &SuppliedLineageView<'_, N>,
    warrant: &WarrantAnswer<'_, '_, N>,
    report: Option<&LineageReport<'_, N>>,
) -> bool {
    ptr::eq(answer.view, view)
        && ptr::eq(answer.warrant, warrant)
        && match &answer.outcome {
            LineageComponentOutcome::ComponentChecked(checked) => {
                ptr::eq(checked.view, view)
                    && ptr::eq(checked.warrant, warrant)
                    && report.is_some_and(|expected| ptr::eq(checked.report, expected))
            }
            _ => report.is_none(),
        }
}

fn make_answer<'v, 'w, 'r, 'a, N: LineageNativeTypes>(
    expected_view: &'v SuppliedLineageView<'a, N>,
    retained_view: &'v SuppliedLineageView<'a, N>,
    expected_warrant: &'w WarrantAnswer<'w, 'a, N>,
    retained_warrant: &'w WarrantAnswer<'w, 'a, N>,
    report: Option<&'r LineageReport<'r, N>>,
    outcome: LineageComponentOutcome<'v, 'w, 'r, 'a, N>,
) -> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    let answer = LineageComponentAnswer {
        view: retained_view,
        warrant: retained_warrant,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_answer_grounds(
        &answer,
        expected_view,
        expected_warrant,
        report
    ));
    answer
}

fn bounded_eq<T>(a: &T, b: &T, same: impl FnOnce(&T, &T) -> bool) -> bool {
    same(a, b)
}
fn equal_hash(a: BlockHash, b: BlockHash) -> bool {
    a.as_bytes() == b.as_bytes()
}

pub fn check_lineage_component<'v, 'w, 'r, 'a, N: LineageProducerPort>(
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    port: &'r mut N,
) -> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    let result = match check_inner(view, warrant, port) {
        Ok(checked) => LineageComponentOutcome::ComponentChecked(checked),
        Err(Failure::Refused(reason)) => LineageComponentOutcome::ComponentRefused(reason),
        Err(Failure::Need(reason)) => LineageComponentOutcome::ComponentNeed(reason),
    };
    let report = match &result {
        LineageComponentOutcome::ComponentChecked(checked) => Some(checked.report),
        _ => None,
    };
    make_answer(view, view, warrant, warrant, report, result)
}
fn check_inner<'v, 'w, 'r, 'a, N: LineageProducerPort>(
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    port: &'r mut N,
) -> Result<CheckedLineageComponent<'v, 'w, 'r, 'a, N>, Failure> {
    let validated = intake(view)?;
    check_warrant(view, warrant)?;
    let report = port.report(&validated)?;
    check_report(view, report)?;
    check_outputs(view, report)?;
    amounts::check_balance(report).map_err(|fault| match fault {
        AmountFault::InsufficientFunds(asset) => {
            Failure::Need(LineageNeed::InsufficientFunds(asset))
        }
        AmountFault::Surplus(asset) => inconsistent(LineageReportField::Balance(asset)),
    })?;
    Ok(make_checked_component(
        view, view, warrant, warrant, report, report,
    ))
}

fn intake<'v, 'a, N: LineageNativeTypes>(
    view: &'v SuppliedLineageView<'a, N>,
) -> Result<ValidatedLineageIntent<'v, 'a, N>, Failure> {
    match view.surrounding_form {
        SurroundingForm::StandaloneHandle => {}
        form => {
            return Err(Failure::Need(LineageNeed::UnsupportedSurroundingForm(
                UnsupportedFormSubject::EnclosingOperation(form),
            )));
        }
    }
    let _context = view
        .context
        .ok_or(LineageNeed::MissingOperand(LineageRole::Context))?;
    let _placement = view
        .placement
        .ok_or(LineageNeed::MissingOperand(LineageRole::Placement))?;
    let _funding = view
        .funding
        .ok_or(LineageNeed::MissingOperand(LineageRole::Funding))?;
    let _candidate = view
        .candidate
        .ok_or(LineageNeed::MissingOperand(LineageRole::Candidate))?;
    let _basis = view
        .basis
        .ok_or(LineageNeed::MissingOperand(LineageRole::Basis))?;
    let requested = view
        .requested_constants
        .ok_or(LineageNeed::MissingOperand(LineageRole::RequestedConstants))?;
    let supplied = view
        .supplied_constants
        .ok_or(LineageNeed::MissingOperand(LineageRole::Constants))?;
    let _configuration = view
        .configuration
        .ok_or(LineageNeed::MissingOperand(LineageRole::Configuration))?;
    let _applicability = view
        .applicability
        .ok_or(LineageNeed::MissingOperand(LineageRole::Applicability))?;
    let _surrounding = view
        .surrounding_intent
        .ok_or(LineageNeed::MissingOperand(LineageRole::SurroundingIntent))?;
    if !amounts::asset_eq(view.selected_asset, view.requested_asset) {
        return Err(invalid(LineageIntentField::SelectedAsset));
    }
    if !bounded_eq(requested, supplied, N::same_constants) {
        return Err(invalid(LineageIntentField::Constants));
    }
    if !amounts::is_positive(view.fixed_deposit)
        || !amounts::amount_eq(view.fixed_deposit, view.requested_deposit)
    {
        return Err(invalid(LineageIntentField::Deposit));
    }
    if view.successor_destination.is_none() {
        return Err(invalid(LineageIntentField::Destination));
    }
    let mut handles = 0usize;
    for (index, input) in view.inputs.iter().enumerate() {
        if matches!(input.role, InputRole::Surrounding | InputRole::Issuing) {
            return Err(invalid(LineageIntentField::InputRole(index)));
        }
        if matches!(input.role, InputRole::Handle { .. }) {
            handles += 1;
        }
        for earlier in &view.inputs[..index] {
            if bounded_eq(input.identity, earlier.identity, N::same_input) {
                return Err(Failure::Refused(LineageRefused::DuplicateInput));
            }
        }
    }
    let cardinality = match view.operation {
        LineageOperation::Source => handles == 0,
        LineageOperation::Continuation => handles == 1,
        LineageOperation::Join => handles >= 2,
    };
    if !cardinality {
        return Err(invalid(LineageIntentField::Cardinality));
    }
    Ok(ValidatedLineageIntent { view })
}

fn check_warrant<N: LineageNativeTypes>(
    view: &SuppliedLineageView<'_, N>,
    warrant: &WarrantAnswer<'_, '_, N>,
) -> Result<(), Failure> {
    if !ptr::eq(view.reliance, warrant.request().subject) {
        return Err(invalid(LineageIntentField::Context));
    }
    if !equal_hash(view.genesis, view.reliance.subject.genesis) {
        return Err(invalid(LineageIntentField::Context));
    }
    let configuration = view
        .configuration
        .ok_or(LineageNeed::MissingOperand(LineageRole::Configuration))?;
    if !bounded_eq(
        configuration,
        view.reliance.subject.configuration,
        N::same_configuration,
    ) {
        return Err(invalid(LineageIntentField::Context));
    }
    let constants = view
        .supplied_constants
        .ok_or(LineageNeed::MissingOperand(LineageRole::Constants))?;
    if !bounded_eq(
        constants,
        view.reliance.subject.constants,
        N::same_constants,
    ) {
        return Err(invalid(LineageIntentField::Constants));
    }
    match (
        view.applicability
            .ok_or(LineageNeed::MissingOperand(LineageRole::Applicability))?,
        &view.reliance.subject.applicability,
    ) {
        (Applicability::SelectedBranch { good: a }, Applicability::SelectedBranch { good: b }) => {
            if !equal_hash(*a, *b) {
                return Err(invalid(LineageIntentField::Applicability));
            }
        }
        (
            Applicability::ConfiguredRule { domain: a },
            Applicability::ConfiguredRule { domain: b },
        ) => {
            if !bounded_eq(*a, *b, N::same_rule_domain) {
                return Err(invalid(LineageIntentField::Applicability));
            }
        }
        _ => return Err(invalid(LineageIntentField::Applicability)),
    }
    match warrant.outcome() {
        WarrantOutcome::Refused(reason) => {
            Err(Failure::Refused(LineageRefused::WarrantRefused(reason)))
        }
        WarrantOutcome::Need(_reason) => Ok(()),
    }
}

fn check_report<N: LineageNativeTypes>(
    view: &SuppliedLineageView<'_, N>,
    report: &LineageReport<'_, N>,
) -> Result<(), Failure> {
    let context = view
        .context
        .ok_or(LineageNeed::MissingOperand(LineageRole::Context))?;
    let placement = view
        .placement
        .ok_or(LineageNeed::MissingOperand(LineageRole::Placement))?;
    let funding = view
        .funding
        .ok_or(LineageNeed::MissingOperand(LineageRole::Funding))?;
    let candidate = view
        .candidate
        .ok_or(LineageNeed::MissingOperand(LineageRole::Candidate))?;
    let basis = view
        .basis
        .ok_or(LineageNeed::MissingOperand(LineageRole::Basis))?;
    let surrounding = view
        .surrounding_intent
        .ok_or(LineageNeed::MissingOperand(LineageRole::SurroundingIntent))?;
    if !bounded_eq(context, report.context, N::same_context) {
        return Err(inconsistent(LineageReportField::Context));
    }
    if !bounded_eq(placement, report.placement, N::same_placement) {
        return Err(inconsistent(LineageReportField::Placement));
    }
    if !bounded_eq(funding, report.funding, N::same_funding) {
        return Err(inconsistent(LineageReportField::Funding));
    }
    if !bounded_eq(candidate, report.candidate, N::same_candidate) {
        return Err(inconsistent(LineageReportField::Candidate));
    }
    if !bounded_eq(basis, report.basis, N::same_basis) {
        return Err(inconsistent(LineageReportField::Basis));
    }
    if !bounded_eq(surrounding, report.surrounding_intent, N::same_spend_intent) {
        return Err(inconsistent(LineageReportField::SurroundingIntent));
    }
    for (index, row) in report.input_credits.iter().enumerate() {
        if matches!(
            row.role,
            LineageInputRole::Surrounding | LineageInputRole::Issuing
        ) {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
        for earlier in &report.input_credits[..index] {
            if row.index == earlier.index {
                return Err(inconsistent(LineageReportField::InputIndex(row.index)));
            }
            if bounded_eq(row.identity, earlier.identity, N::same_input) {
                return Err(inconsistent(LineageReportField::Input(index)));
            }
        }
        let mut matches = 0usize;
        for intent in view.inputs {
            if bounded_eq(row.identity, intent.identity, N::same_input) {
                matches += 1;
                check_input(intent, row, index)?;
            }
        }
        if matches != 1 {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
    }
    for (index, intent) in view.inputs.iter().enumerate() {
        let mut matches = 0usize;
        for row in report.input_credits {
            if bounded_eq(intent.identity, row.identity, N::same_input) {
                matches += 1;
            }
        }
        if matches != 1 {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
    }
    if let Some((index, _issuance)) = report.issuance_credits.iter().enumerate().next() {
        return Err(inconsistent(LineageReportField::Issuance(index)));
    }
    Ok(())
}

fn check_input<N: LineageNativeTypes>(
    intent: &InputIntent<'_, N>,
    row: &LineageInputCredit<'_, N>,
    index: usize,
) -> Result<(), Failure> {
    if !amounts::asset_eq(intent.asset, row.asset) || !amounts::amount_eq(intent.amount, row.amount)
    {
        return Err(inconsistent(LineageReportField::Input(index)));
    }
    if !bounded_eq(intent.spend_intent, row.spend_intent, N::same_spend_intent) {
        return Err(inconsistent(LineageReportField::Input(index)));
    }
    match (&intent.role, row.role) {
        (
            InputRole::Handle {
                program,
                constants,
                birth,
                branch,
                availability,
            },
            LineageInputRole::Handle,
        ) => {
            // Supplied and reported binding, then six reported handle presences (´conv:lccharge:units´).
            if intent.binding.is_some() {
                return Err(inconsistent(LineageReportField::Binding(index)));
            }
            if row.binding.is_some() {
                return Err(inconsistent(LineageReportField::Binding(index)));
            }
            let rp = row
                .program
                .ok_or_else(|| inconsistent(LineageReportField::Input(index)))?;
            let rc = row
                .constants
                .ok_or_else(|| inconsistent(LineageReportField::Input(index)))?;
            let rb = row
                .birth
                .ok_or_else(|| inconsistent(LineageReportField::Input(index)))?;
            let rbr = row
                .branch
                .ok_or_else(|| inconsistent(LineageReportField::Input(index)))?;
            let ra = row
                .availability
                .ok_or_else(|| inconsistent(LineageReportField::Input(index)))?;
            if row.public_witness.is_none()
                || !bounded_eq(*program, rp, N::same_program)
                || !bounded_eq(*constants, rc, N::same_constants)
                || !bounded_eq(*birth, rb, N::same_birth)
                || !bounded_eq(*branch, rbr, N::same_branch)
                || !bounded_eq(*availability, ra, N::same_availability)
            {
                return Err(inconsistent(LineageReportField::Input(index)));
            }
        }
        (InputRole::Handle { .. }, _) => {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
        (InputRole::Source, LineageInputRole::Source)
        | (InputRole::Funding, LineageInputRole::Funding)
        | (InputRole::Surrounding, LineageInputRole::Surrounding)
        | (InputRole::Issuing, LineageInputRole::Issuing) => {
            // The supplied and reported private-binding presences (´conv:lccharge:units´).
            let expected = intent
                .binding
                .ok_or(LineageNeed::MissingOperand(LineageRole::PrivateBinding))?;
            let reported = row
                .binding
                .ok_or(LineageNeed::MissingOperand(LineageRole::PrivateBinding))?;
            if !bounded_eq(expected, reported, N::same_binding) {
                return Err(inconsistent(LineageReportField::Binding(index)));
            }
        }
        _ => return Err(inconsistent(LineageReportField::Input(index))),
    }
    Ok(())
}

fn check_outputs<N: LineageNativeTypes>(
    view: &SuppliedLineageView<'_, N>,
    report: &LineageReport<'_, N>,
) -> Result<(), Failure> {
    let mut successors = 0usize;
    for (index, output) in report.output_debits.iter().enumerate() {
        for prior in &report.output_debits[..index] {
            if output.position == prior.position {
                return Err(inconsistent(LineageReportField::Output(output.position)));
            }
        }
        match &output.role {
            LineageOutputRole::Successor {
                program,
                constants,
                destination,
                output: _,
            } => {
                successors += 1;
                if output.position != 0
                    || !amounts::asset_eq(output.asset, view.selected_asset)
                    || !amounts::amount_eq(output.amount, view.fixed_deposit)
                    || !bounded_eq(*program, view.reliance.expected.program, N::same_program)
                    || !bounded_eq(
                        *constants,
                        view.supplied_constants
                            .ok_or(LineageNeed::MissingOperand(LineageRole::Constants))?,
                        N::same_constants,
                    )
                    || !bounded_eq(
                        *destination,
                        view.successor_destination
                            .ok_or(LineageNeed::MissingOperand(LineageRole::Destination))?,
                        N::same_destination,
                    )
                {
                    return Err(inconsistent(LineageReportField::Successor));
                }
            }
            LineageOutputRole::Change {
                destination,
                output: _,
            } => {
                if !match_destination::<N>(output.asset, destination, view.change.len(), |index| {
                    (view.change[index].asset, view.change[index].destination)
                }) {
                    return Err(inconsistent(LineageReportField::Change(output.position)));
                }
            }
            LineageOutputRole::Surplus {
                destination,
                output: _,
            } => {
                if !match_destination::<N>(output.asset, destination, view.surplus.len(), |index| {
                    (view.surplus[index].asset, view.surplus[index].destination)
                }) {
                    return Err(inconsistent(LineageReportField::Surplus(output.position)));
                }
            }
            LineageOutputRole::Fee => {
                if !amounts::asset_eq(output.asset, view.fee_asset) {
                    return Err(inconsistent(LineageReportField::Fee));
                }
            }
            LineageOutputRole::Surrounding { intent, output: _ } => {
                let _ = intent;
                return Err(inconsistent(LineageReportField::Output(output.position)));
            }
        }
    }
    if successors != 1 {
        return Err(inconsistent(LineageReportField::Successor));
    }
    if amounts::fee_ordering(report, view.maximum_fee) == Ordering::Greater {
        return Err(inconsistent(LineageReportField::Fee));
    }
    Ok(())
}

fn match_destination<'a, N: LineageNativeTypes>(
    asset: NativeAsset,
    destination: &N::Destination,
    count: usize,
    at: impl Fn(usize) -> (NativeAsset, &'a N::Destination),
) -> bool
where
    N::Destination: 'a,
{
    for index in 0..count {
        let (allowed_asset, allowed_destination) = at(index);
        if amounts::asset_eq(asset, allowed_asset)
            && bounded_eq(destination, allowed_destination, N::same_destination)
        {
            return true;
        }
    }
    false
}

impl<'a, N: LineageNativeTypes> AmountRows<'a> for LineageReport<'a, N> {
    fn row_count(&self) -> u128 {
        self.input_credits.len() as u128
            + self.issuance_credits.len() as u128
            + self.output_debits.len() as u128
    }
    fn row_at(&self, index: u128) -> AmountRow<'a> {
        if index < self.input_credits.len() as u128 {
            let row = &self.input_credits[index as usize];
            return AmountRow {
                asset: row.asset,
                amount: row.amount,
                credit: true,
            };
        }
        let index = index - self.input_credits.len() as u128;
        if index < self.issuance_credits.len() as u128 {
            let row = &self.issuance_credits[index as usize];
            return AmountRow {
                asset: row.asset,
                amount: row.amount,
                credit: true,
            };
        }
        let row = &self.output_debits[(index - self.issuance_credits.len() as u128) as usize];
        AmountRow {
            asset: row.asset,
            amount: row.amount,
            credit: false,
        }
    }
}

impl<'a, N: LineageNativeTypes> FeeRows<'a> for LineageReport<'a, N> {
    fn fee_count(&self) -> usize {
        self.output_debits.len()
    }
    fn fee_at(&self, index: usize) -> FeeRow<'a> {
        let row = &self.output_debits[index];
        FeeRow {
            amount: row.amount,
            fee: matches!(&row.role, LineageOutputRole::Fee),
        }
    }
}

#[cfg(test)]
mod tests;
