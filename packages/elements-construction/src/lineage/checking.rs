//! Conditional lineage component checking (´sig:lccheck:call´).

use core::cmp::Ordering;
use core::mem::size_of;
use core::ptr;
use elements_oracle::border::{
    Applicability, ChargeReason, Dimension, LocalUsage, WarrantAnswer, WarrantOutcome,
    WarrantRefused,
};
use elements_witness_types::{BlockHash, NativeAsset};

use crate::accounting::{ChargeFault, ConstructionCharge};
use crate::amounts::{self, AmountFault, AmountRow, AmountRows, FeeRow, FeeRows};

use super::port::{
    LineageInputCredit, LineageInputRole, LineageOutputRole, LineageProducerAdmission,
    LineageProducerPort, LineageReport,
};
use super::values::{
    InputIntent, InputRole, LineageNativeTypes, LineageOperation, SuppliedLineageView,
    SurroundingForm,
};
use super::warrant::warrant_allowance;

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
    Producer,
    Context,
    Placement,
    Funding,
    Candidate,
    Basis,
    RequestedConstants,
    SuppliedConstants,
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
    UnavailableChargeBound(LineageRole),
    InsufficientFunds(NativeAsset),
    ExhaustedDimension(Dimension),
    UnrepresentableCharge(Dimension),
    Capability(LineageRole),
    WarrantAllowance {
        dimension: Dimension,
        reason: ChargeReason,
    },
}

pub struct ValidatedLineageIntent<'v, 'a, N: LineageNativeTypes> {
    view: &'v SuppliedLineageView<'a, N>,
}

impl<'v, 'a, N: LineageNativeTypes> ValidatedLineageIntent<'v, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedLineageView<'a, N> {
        self.view
    }
}

impl From<ChargeFault> for LineageNeed {
    fn from(value: ChargeFault) -> Self {
        match value {
            ChargeFault::ExhaustedDimension(dimension) => Self::ExhaustedDimension(dimension),
            ChargeFault::UnrepresentableCharge(dimension) => Self::UnrepresentableCharge(dimension),
        }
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

impl From<ChargeFault> for Failure {
    fn from(value: ChargeFault) -> Self {
        Self::Need(value.into())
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
    usage: LocalUsage,
    outcome: LineageComponentOutcome<'v, 'w, 'r, 'a, N>,
}

impl<'v, 'w, 'r, 'a, N: LineageNativeTypes> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedLineageView<'a, N> {
        self.view
    }
    pub const fn warrant(&self) -> &'w WarrantAnswer<'w, 'a, N> {
        self.warrant
    }
    pub const fn usage(&self) -> LocalUsage {
        self.usage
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
    usage: LocalUsage,
    outcome: LineageComponentOutcome<'v, 'w, 'r, 'a, N>,
) -> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    let answer = LineageComponentAnswer {
        view: retained_view,
        warrant: retained_warrant,
        usage,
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

fn bounded_eq<T>(
    a: &T,
    b: &T,
    bound: Option<usize>,
    same: impl FnOnce(&T, &T) -> bool,
    role: LineageRole,
    charge: &mut ConstructionCharge,
) -> Result<bool, LineageNeed> {
    let bound = bound.ok_or(LineageNeed::UnavailableChargeBound(role))?;
    charge.reserve_work(bound)?;
    Ok(same(a, b))
}

fn equal_hash(
    a: BlockHash,
    b: BlockHash,
    charge: &mut ConstructionCharge,
) -> Result<bool, ChargeFault> {
    charge.input(64)?;
    charge.reserve_work(32)?;
    Ok(a.as_bytes() == b.as_bytes())
}

fn stack_bound<N: LineageNativeTypes>() -> Result<usize, LineageNeed> {
    [
        size_of::<SuppliedLineageView<'_, N>>(),
        size_of::<LineageComponentAnswer<'_, '_, '_, '_, N>>(),
        size_of::<LineageReport<'_, N>>(),
        size_of::<ConstructionCharge>(),
        size_of::<LineageInputCredit<'_, N>>(),
        size_of::<AmountRow<'_>>(),
        size_of::<u128>() * 2,
        768,
    ]
    .into_iter()
    .try_fold(0usize, |n, size| {
        n.checked_add(size)
            .ok_or(LineageNeed::UnrepresentableCharge(
                Dimension::TemporaryBytes,
            ))
    })
}

pub fn check_lineage_component<'v, 'w, 'r, 'a, N: LineageProducerPort>(
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    port: &'r mut N,
    charge: &mut ConstructionCharge,
) -> LineageComponentAnswer<'v, 'w, 'r, 'a, N> {
    let result = match stack_bound::<N>().and_then(|bound| {
        charge.reserve_temp(bound)?;
        let result = check_inner(view, warrant, port, charge);
        charge.release_temp(bound)?;
        Ok(result)
    }) {
        Ok(Ok(checked)) => LineageComponentOutcome::ComponentChecked(checked),
        Ok(Err(Failure::Refused(reason))) => LineageComponentOutcome::ComponentRefused(reason),
        Ok(Err(Failure::Need(reason))) | Err(reason) => {
            LineageComponentOutcome::ComponentNeed(reason)
        }
    };
    let report = match &result {
        LineageComponentOutcome::ComponentChecked(checked) => Some(checked.report),
        _ => None,
    };
    make_answer(view, view, warrant, warrant, report, charge.usage(), result)
}

fn check_inner<'v, 'w, 'r, 'a, N: LineageProducerPort>(
    view: &'v SuppliedLineageView<'a, N>,
    warrant: &'w WarrantAnswer<'w, 'a, N>,
    port: &'r mut N,
    charge: &mut ConstructionCharge,
) -> Result<CheckedLineageComponent<'v, 'w, 'r, 'a, N>, Failure> {
    let validated = intake(view, charge)?;
    check_warrant(view, warrant, charge)?;
    charge.reserve_work(1)?;
    let bound = N::producer_call_charge()
        .ok_or(LineageNeed::UnavailableChargeBound(LineageRole::Producer))?;
    let reservation = charge.reserve_port(bound)?;
    let report_result = port.report(&validated);
    charge.release_port(reservation)?;
    let report = report_result?;
    check_report(view, report, charge)?;
    check_outputs(view, report, charge)?;
    amounts::check_balance(report, charge).map_err(|fault| match fault {
        AmountFault::Charge(fault) => Failure::Need(fault.into()),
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
    charge: &mut ConstructionCharge,
) -> Result<ValidatedLineageIntent<'v, 'a, N>, Failure> {
    charge.reserve_work(1)?;
    charge.input(1)?;
    match view.surrounding_form {
        SurroundingForm::StandaloneHandle => {}
        form => {
            return Err(Failure::Need(LineageNeed::UnsupportedSurroundingForm(
                UnsupportedFormSubject::EnclosingOperation(form),
            )));
        }
    }
    let base = 96usize
        .checked_add(view.fixed_deposit.as_bytes().len())
        .and_then(|n| n.checked_add(view.requested_deposit.as_bytes().len()))
        .and_then(|n| n.checked_add(view.maximum_fee.as_bytes().len()))
        // The operation, ten optional operands and successor destination each have a tag or presence byte (´conv:lccharge:units´).
        .and_then(|n| n.checked_add(12))
        .ok_or(LineageNeed::UnrepresentableCharge(Dimension::InputBytes))?;
    charge.input(base)?;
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
        .ok_or(LineageNeed::MissingOperand(LineageRole::SuppliedConstants))?;
    let _configuration = view
        .configuration
        .ok_or(LineageNeed::MissingOperand(LineageRole::Configuration))?;
    let _applicability = view
        .applicability
        .ok_or(LineageNeed::MissingOperand(LineageRole::Applicability))?;
    let _surrounding = view
        .surrounding_intent
        .ok_or(LineageNeed::MissingOperand(LineageRole::SurroundingIntent))?;
    if !amounts::asset_eq(view.selected_asset, view.requested_asset, charge)? {
        return Err(invalid(LineageIntentField::SelectedAsset));
    }
    if !bounded_eq(
        requested,
        supplied,
        N::constants_equality_work_bound(),
        N::same_constants,
        LineageRole::Constants,
        charge,
    )? {
        return Err(invalid(LineageIntentField::Constants));
    }
    if !amounts::is_positive(view.fixed_deposit, charge)?
        || !amounts::amount_eq(view.fixed_deposit, view.requested_deposit, charge)?
    {
        return Err(invalid(LineageIntentField::Deposit));
    }
    if view.successor_destination.is_none() {
        return Err(invalid(LineageIntentField::Destination));
    }
    let mut handles = 0usize;
    for (index, input) in view.inputs.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(1 + 32 + input.amount.as_bytes().len())?;
        if matches!(input.role, InputRole::Surrounding | InputRole::Issuing) {
            return Err(invalid(LineageIntentField::InputRole(index)));
        }
        if matches!(input.role, InputRole::Handle { .. }) {
            handles = handles
                .checked_add(1)
                .ok_or(LineageNeed::UnrepresentableCharge(Dimension::WorkUnits))?;
        }
        for earlier in &view.inputs[..index] {
            charge.reserve_work(1)?;
            if bounded_eq(
                input.identity,
                earlier.identity,
                N::input_equality_bound(),
                N::same_input,
                LineageRole::Input,
                charge,
            )? {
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
    for change in view.change {
        charge.reserve_work(1)?;
        charge.input(32)?;
        let _ = change;
    }
    for surplus in view.surplus {
        charge.reserve_work(1)?;
        charge.input(32)?;
        let _ = surplus;
    }
    Ok(ValidatedLineageIntent { view })
}

fn check_warrant<N: LineageNativeTypes>(
    view: &SuppliedLineageView<'_, N>,
    warrant: &WarrantAnswer<'_, '_, N>,
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    if !ptr::eq(view.reliance, warrant.request().subject) {
        return Err(invalid(LineageIntentField::Context));
    }
    if !equal_hash(view.genesis, view.reliance.subject.genesis, charge)? {
        return Err(invalid(LineageIntentField::Context));
    }
    let configuration = view
        .configuration
        .ok_or(LineageNeed::MissingOperand(LineageRole::Configuration))?;
    if !bounded_eq(
        configuration,
        view.reliance.subject.configuration,
        N::configuration_equality_work_bound(),
        N::same_configuration,
        LineageRole::Configuration,
        charge,
    )? {
        return Err(invalid(LineageIntentField::Context));
    }
    let constants = view
        .supplied_constants
        .ok_or(LineageNeed::MissingOperand(LineageRole::Constants))?;
    if !bounded_eq(
        constants,
        view.reliance.subject.constants,
        N::constants_equality_work_bound(),
        N::same_constants,
        LineageRole::Constants,
        charge,
    )? {
        return Err(invalid(LineageIntentField::Constants));
    }
    match (
        view.applicability
            .ok_or(LineageNeed::MissingOperand(LineageRole::Applicability))?,
        &view.reliance.subject.applicability,
    ) {
        (Applicability::SelectedBranch { good: a }, Applicability::SelectedBranch { good: b }) => {
            if !equal_hash(*a, *b, charge)? {
                return Err(invalid(LineageIntentField::Applicability));
            }
        }
        (
            Applicability::ConfiguredRule { domain: a },
            Applicability::ConfiguredRule { domain: b },
        ) => {
            if !bounded_eq(
                *a,
                *b,
                N::rule_domain_equality_work_bound(),
                N::same_rule_domain,
                LineageRole::RuleDomain,
                charge,
            )? {
                return Err(invalid(LineageIntentField::Applicability));
            }
        }
        _ => return Err(invalid(LineageIntentField::Applicability)),
    }
    match warrant.outcome() {
        WarrantOutcome::Refused(reason) => {
            Err(Failure::Refused(LineageRefused::WarrantRefused(reason)))
        }
        WarrantOutcome::AllowanceSpent { dimension, reason } => {
            Err(Failure::Need(warrant_allowance(dimension, reason)))
        }
        WarrantOutcome::Need(_reason) => Ok(()),
    }
}

fn check_report<N: LineageNativeTypes>(
    view: &SuppliedLineageView<'_, N>,
    report: &LineageReport<'_, N>,
    charge: &mut ConstructionCharge,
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
    if !bounded_eq(
        context,
        report.context,
        N::context_equality_bound(),
        N::same_context,
        LineageRole::Context,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::Context));
    }
    if !bounded_eq(
        placement,
        report.placement,
        N::placement_equality_bound(),
        N::same_placement,
        LineageRole::Placement,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::Placement));
    }
    if !bounded_eq(
        funding,
        report.funding,
        N::funding_equality_bound(),
        N::same_funding,
        LineageRole::Funding,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::Funding));
    }
    if !bounded_eq(
        candidate,
        report.candidate,
        N::candidate_equality_bound(),
        N::same_candidate,
        LineageRole::Candidate,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::Candidate));
    }
    if !bounded_eq(
        basis,
        report.basis,
        N::basis_equality_bound(),
        N::same_basis,
        LineageRole::Basis,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::Basis));
    }
    if !bounded_eq(
        surrounding,
        report.surrounding_intent,
        N::spend_intent_equality_bound(),
        N::same_spend_intent,
        LineageRole::SurroundingIntent,
        charge,
    )? {
        return Err(inconsistent(LineageReportField::SurroundingIntent));
    }
    for (index, row) in report.input_credits.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(8 + 1 + 32 + row.amount.as_bytes().len())?;
        if matches!(
            row.role,
            LineageInputRole::Surrounding | LineageInputRole::Issuing
        ) {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
        for earlier in &report.input_credits[..index] {
            charge.reserve_work(1)?;
            if row.index == earlier.index {
                return Err(inconsistent(LineageReportField::InputIndex(row.index)));
            }
            if bounded_eq(
                row.identity,
                earlier.identity,
                N::input_equality_bound(),
                N::same_input,
                LineageRole::Input,
                charge,
            )? {
                return Err(inconsistent(LineageReportField::Input(index)));
            }
        }
        let mut matches = 0usize;
        for intent in view.inputs {
            charge.reserve_work(1)?;
            if bounded_eq(
                row.identity,
                intent.identity,
                N::input_equality_bound(),
                N::same_input,
                LineageRole::Input,
                charge,
            )? {
                matches += 1;
                check_input(intent, row, index, charge)?;
            }
        }
        if matches != 1 {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
    }
    for (index, intent) in view.inputs.iter().enumerate() {
        let mut matches = 0usize;
        for row in report.input_credits {
            charge.reserve_work(1)?;
            if bounded_eq(
                intent.identity,
                row.identity,
                N::input_equality_bound(),
                N::same_input,
                LineageRole::Input,
                charge,
            )? {
                matches += 1;
            }
        }
        if matches != 1 {
            return Err(inconsistent(LineageReportField::Input(index)));
        }
    }
    if let Some((index, issuance)) = report.issuance_credits.iter().enumerate().next() {
        charge.reserve_work(1)?;
        charge.input(32 + issuance.amount.as_bytes().len())?;
        return Err(inconsistent(LineageReportField::Issuance(index)));
    }
    Ok(())
}

fn check_input<N: LineageNativeTypes>(
    intent: &InputIntent<'_, N>,
    row: &LineageInputCredit<'_, N>,
    index: usize,
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    if !amounts::asset_eq(intent.asset, row.asset, charge)?
        || !amounts::amount_eq(intent.amount, row.amount, charge)?
    {
        return Err(inconsistent(LineageReportField::Input(index)));
    }
    if !bounded_eq(
        intent.spend_intent,
        row.spend_intent,
        N::spend_intent_equality_bound(),
        N::same_spend_intent,
        LineageRole::SpendIntent,
        charge,
    )? {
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
            charge.input(8)?;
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
                || !bounded_eq(
                    *program,
                    rp,
                    N::program_equality_work_bound(),
                    N::same_program,
                    LineageRole::Program,
                    charge,
                )?
                || !bounded_eq(
                    *constants,
                    rc,
                    N::constants_equality_work_bound(),
                    N::same_constants,
                    LineageRole::Constants,
                    charge,
                )?
                || !bounded_eq(
                    *birth,
                    rb,
                    N::birth_equality_bound(),
                    N::same_birth,
                    LineageRole::Birth,
                    charge,
                )?
                || !bounded_eq(
                    *branch,
                    rbr,
                    N::branch_equality_bound(),
                    N::same_branch,
                    LineageRole::Branch,
                    charge,
                )?
                || !bounded_eq(
                    *availability,
                    ra,
                    N::availability_equality_bound(),
                    N::same_availability,
                    LineageRole::Availability,
                    charge,
                )?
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
            charge.input(2)?;
            let expected = intent
                .binding
                .ok_or(LineageNeed::MissingOperand(LineageRole::PrivateBinding))?;
            let reported = row
                .binding
                .ok_or(LineageNeed::MissingOperand(LineageRole::PrivateBinding))?;
            if !bounded_eq(
                expected,
                reported,
                N::binding_equality_bound(),
                N::same_binding,
                LineageRole::Binding,
                charge,
            )? {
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
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    let mut successors = 0usize;
    for (index, output) in report.output_debits.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(8 + 32 + 1 + output.amount.as_bytes().len())?;
        for prior in &report.output_debits[..index] {
            charge.reserve_work(1)?;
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
                    || !amounts::asset_eq(output.asset, view.selected_asset, charge)?
                    || !amounts::amount_eq(output.amount, view.fixed_deposit, charge)?
                    || !bounded_eq(
                        *program,
                        view.reliance.expected.program,
                        N::program_equality_work_bound(),
                        N::same_program,
                        LineageRole::Program,
                        charge,
                    )?
                    || !bounded_eq(
                        *constants,
                        view.supplied_constants
                            .ok_or(LineageNeed::MissingOperand(LineageRole::Constants))?,
                        N::constants_equality_work_bound(),
                        N::same_constants,
                        LineageRole::Constants,
                        charge,
                    )?
                    || !bounded_eq(
                        *destination,
                        view.successor_destination
                            .ok_or(LineageNeed::MissingOperand(LineageRole::Destination))?,
                        N::destination_equality_bound(),
                        N::same_destination,
                        LineageRole::Destination,
                        charge,
                    )?
                {
                    return Err(inconsistent(LineageReportField::Successor));
                }
            }
            LineageOutputRole::Change {
                destination,
                output: _,
            } => {
                if !match_destination::<N>(
                    output.asset,
                    destination,
                    view.change.len(),
                    |index| (view.change[index].asset, view.change[index].destination),
                    charge,
                )? {
                    return Err(inconsistent(LineageReportField::Change(output.position)));
                }
            }
            LineageOutputRole::Surplus {
                destination,
                output: _,
            } => {
                if !match_destination::<N>(
                    output.asset,
                    destination,
                    view.surplus.len(),
                    |index| (view.surplus[index].asset, view.surplus[index].destination),
                    charge,
                )? {
                    return Err(inconsistent(LineageReportField::Surplus(output.position)));
                }
            }
            LineageOutputRole::Fee => {
                if !amounts::asset_eq(output.asset, view.fee_asset, charge)? {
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
    if amounts::fee_ordering(report, view.maximum_fee, charge)? == Ordering::Greater {
        return Err(inconsistent(LineageReportField::Fee));
    }
    Ok(())
}

fn match_destination<'a, N: LineageNativeTypes>(
    asset: NativeAsset,
    destination: &N::Destination,
    count: usize,
    at: impl Fn(usize) -> (NativeAsset, &'a N::Destination),
    charge: &mut ConstructionCharge,
) -> Result<bool, Failure>
where
    N::Destination: 'a,
{
    for index in 0..count {
        charge.reserve_work(1)?;
        let (allowed_asset, allowed_destination) = at(index);
        if amounts::asset_eq(asset, allowed_asset, charge)?
            && bounded_eq(
                destination,
                allowed_destination,
                N::destination_equality_bound(),
                N::same_destination,
                LineageRole::Destination,
                charge,
            )?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

impl<'a, N: LineageNativeTypes> AmountRows<'a> for LineageReport<'a, N> {
    fn row_count(&self) -> Result<usize, ChargeFault> {
        let n = self
            .input_credits
            .len()
            .checked_add(self.issuance_credits.len())
            .and_then(|n| n.checked_add(self.output_debits.len()))
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        u64::try_from(n).map_err(|_| ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        Ok(n)
    }
    fn row_at(&self, index: usize) -> AmountRow<'a> {
        if let Some(row) = self.input_credits.get(index) {
            return AmountRow {
                asset: row.asset,
                amount: row.amount,
                credit: true,
            };
        }
        let index = index - self.input_credits.len();
        if let Some(row) = self.issuance_credits.get(index) {
            return AmountRow {
                asset: row.asset,
                amount: row.amount,
                credit: true,
            };
        }
        let row = &self.output_debits[index - self.issuance_credits.len()];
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
