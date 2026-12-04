//! Metered component consistency over genuine intake and a typed report (´alg:pccheck:sequence´).

use core::cmp::Ordering;
use core::mem::size_of;
use core::ptr;
use elements_oracle::border::{Dimension, FamilyVersion, LocalUsage};
use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::accounting::{ChargeFault, ConstructionCharge};
use crate::amounts::{
    self, AmountFault, AmountRow, AmountRows, FeeRow, FeeRows, UnsignedMagnitude, amount_eq,
    asset_eq, fee_ordering,
};
use crate::intent::{
    self, ConstructionNativeTypes, DeclarationPlacementView, PlacementView, RequestIntakeAnswer,
    RequestIntakeOutcome, RequestView, Role, SuppliedDeclarationView, SuppliedIssuanceView,
    SuppliedMovementView,
};

use super::port::ConstructionProducerPort;
use super::values::{
    CarrierSubject, CheckedConstructionComponent, ConstructionComponentAnswer,
    ConstructionComponentNeed, ConstructionComponentOutcome, ConstructionComponentRefusal,
    ConstructionReportTypes, DeclarationCarrier, IssuanceSection, MovementSection, OutputRole,
    ProducerAdmission, ReportBody, ReportOperation, ReportRef, ReportSubject, ReportedPlacement,
};

enum Failure {
    Refused(ConstructionComponentRefusal),
    Need(ConstructionComponentNeed),
}

type Checked<T> = Result<T, Failure>;

impl From<ConstructionComponentNeed> for Failure {
    fn from(value: ConstructionComponentNeed) -> Self {
        Self::Need(value)
    }
}

impl From<ChargeFault> for ConstructionComponentNeed {
    fn from(value: ChargeFault) -> Self {
        match value {
            ChargeFault::ExhaustedDimension(dimension) => Self::ExhaustedDimension(dimension),
            ChargeFault::UnrepresentableCharge(dimension) => Self::UnrepresentableCharge(dimension),
        }
    }
}

impl From<ChargeFault> for Failure {
    fn from(value: ChargeFault) -> Self {
        Self::Need(value.into())
    }
}

fn inconsistent(subject: ReportSubject) -> Failure {
    Failure::Refused(ConstructionComponentRefusal::InconsistentReport(subject))
}

fn missing(subject: ReportSubject) -> Failure {
    Failure::Need(ConstructionComponentNeed::MissingEvidence(subject))
}

fn visit(charge: &mut ConstructionCharge, bytes: usize) -> Checked<()> {
    charge.reserve_work(1)?;
    charge.input(bytes)?;
    Ok(())
}

fn work(charge: &mut ConstructionCharge, units: usize) -> Checked<()> {
    charge.reserve_work(units)?;
    Ok(())
}

fn bounded_eq<T>(
    left: &T,
    right: &T,
    bound: Option<usize>,
    subject: ReportSubject,
    compare: impl FnOnce(&T, &T) -> bool,
    charge: &mut ConstructionCharge,
) -> Checked<bool> {
    let bound = bound.ok_or(ConstructionComponentNeed::UnavailableChargeBound(subject))?;
    work(charge, bound)?;
    Ok(compare(left, right))
}

fn same_subject(
    left: OutputSubject,
    right: OutputSubject,
    charge: &mut ConstructionCharge,
) -> Checked<bool> {
    work(charge, 40)?;
    Ok(left == right)
}

fn same_transaction(
    left: TransactionId,
    right: TransactionId,
    charge: &mut ConstructionCharge,
) -> Checked<bool> {
    work(charge, 32)?;
    Ok(left == right)
}

fn same_word(left: &[u8; 32], right: &[u8; 32], charge: &mut ConstructionCharge) -> Checked<bool> {
    work(charge, 32)?;
    Ok(left == right)
}

fn same_version(
    left: FamilyVersion,
    right: FamilyVersion,
    charge: &mut ConstructionCharge,
) -> Checked<bool> {
    work(charge, 24)?;
    Ok(left == right)
}

fn same_asset(
    left: NativeAsset,
    right: NativeAsset,
    charge: &mut ConstructionCharge,
) -> Checked<bool> {
    Ok(asset_eq(left, right, charge)?)
}

fn one(
    charge: &mut ConstructionCharge,
    amount: Option<UnsignedMagnitude<'_>>,
    subject: ReportSubject,
) -> Checked<bool> {
    let amount = amount.ok_or_else(|| missing(subject))?;
    Ok(amount_eq(
        amount,
        UnsignedMagnitude::from_bytes(&[1]),
        charge,
    )?)
}

fn layout<N: ConstructionReportTypes>() -> Result<usize, ConstructionComponentNeed> {
    // Include the answer, typed report descriptors, account, row and arithmetic locals,
    // with an overlapping 512-byte call frame (´alg:pcport:lifetime´).
    [
        size_of::<ConstructionComponentAnswer<'_, '_, N>>(),
        size_of::<RequestIntakeAnswer<'_, N>>(),
        size_of::<ReportRef<'_, N>>(),
        size_of::<ReportBody<'_, N>>(),
        size_of::<ConstructionCharge>(),
        size_of::<super::values::InputCredit<'_, N>>(),
        size_of::<super::values::OutputDebit<'_, N>>(),
        size_of::<u128>() * 2,
        size_of::<NativeAsset>() * 2,
        512,
    ]
    .into_iter()
    .try_fold(0usize, |total, size| {
        total
            .checked_add(size)
            .ok_or(ConstructionComponentNeed::UnrepresentableCharge(
                Dimension::TemporaryBytes,
            ))
    })
}

fn same_answer_grounds<N: ConstructionReportTypes>(
    answer: &ConstructionComponentAnswer<'_, '_, N>,
    expected_view: &RequestView<'_, N>,
    report: Option<&ReportRef<'_, N>>,
    candidate: &N::Candidate,
    basis: &N::Basis,
) -> bool {
    let same_view = match (&answer.view, expected_view) {
        (RequestView::Issuance(a), RequestView::Issuance(b)) => ptr::eq(*a, *b),
        (RequestView::Movement(a), RequestView::Movement(b)) => ptr::eq(*a, *b),
        (RequestView::Declaration(a), RequestView::Declaration(b)) => ptr::eq(*a, *b),
        _ => false,
    };
    if !same_view {
        return false;
    }
    match (&answer.outcome, report) {
        (ConstructionComponentOutcome::ComponentChecked(checked), Some(expected)) => {
            let same_report = match (&checked.report, expected) {
                (ReportRef::Issuance(a), ReportRef::Issuance(b)) => ptr::eq(*a, *b),
                (ReportRef::Movement(a), ReportRef::Movement(b)) => ptr::eq(*a, *b),
                (ReportRef::Declaration(a), ReportRef::Declaration(b)) => ptr::eq(*a, *b),
                _ => false,
            };
            same_report
                && ptr::eq(checked.candidate, candidate)
                && ptr::eq(checked.basis, basis)
                && match (checked.intake.view(), expected_view) {
                    (RequestView::Issuance(a), RequestView::Issuance(b)) => ptr::eq(*a, *b),
                    (RequestView::Movement(a), RequestView::Movement(b)) => ptr::eq(*a, *b),
                    (RequestView::Declaration(a), RequestView::Declaration(b)) => ptr::eq(*a, *b),
                    _ => false,
                }
        }
        (ConstructionComponentOutcome::ComponentChecked(_), None) => false,
        (_, None) => true,
        (_, Some(_)) => false,
    }
}

fn make_answer<'v, 'r, N: ConstructionReportTypes>(
    expected_view: &RequestView<'v, N>,
    retained_view: RequestView<'v, N>,
    report: Option<ReportRef<'r, N>>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    usage: LocalUsage,
    outcome: ConstructionComponentOutcome<'v, 'r, N>,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    let answer = ConstructionComponentAnswer {
        view: retained_view,
        usage,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_answer_grounds(
        &answer,
        expected_view,
        report.as_ref(),
        candidate,
        basis
    ));
    answer
}

pub fn check_issuance_component<'v, 'r, N: ConstructionProducerPort>(
    view: &'v SuppliedIssuanceView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
    charge: &mut ConstructionCharge,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Issuance(view),
        candidate,
        basis,
        port,
        admission,
        charge,
    )
}

pub fn check_movement_component<'v, 'r, N: ConstructionProducerPort>(
    view: &'v SuppliedMovementView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
    charge: &mut ConstructionCharge,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Movement(view),
        candidate,
        basis,
        port,
        admission,
        charge,
    )
}

pub fn check_declaration_component<'v, 'r, N: ConstructionProducerPort>(
    view: &'v SuppliedDeclarationView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
    charge: &mut ConstructionCharge,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Declaration(view),
        candidate,
        basis,
        port,
        admission,
        charge,
    )
}

fn check<'v, 'r, N: ConstructionProducerPort>(
    view: RequestView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
    charge: &mut ConstructionCharge,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    let result = match layout::<N>().and_then(|bytes| {
        charge
            .reserve_temp(bytes)
            .map(|()| bytes)
            .map_err(Into::into)
    }) {
        Ok(bytes) => {
            let result = check_inner(&view, candidate, basis, port, admission, charge);
            let release = charge.release_temp(bytes);
            match release {
                Ok(()) => result,
                Err(fault) => Err(fault.into()),
            }
        }
        Err(reason) => Err(reason.into()),
    };
    let outcome = match result {
        Ok(checked) => ConstructionComponentOutcome::ComponentChecked(checked),
        Err(Failure::Refused(reason)) => ConstructionComponentOutcome::ComponentRefused(reason),
        Err(Failure::Need(reason)) => ConstructionComponentOutcome::ComponentNeed(reason),
    };
    let report = match &outcome {
        ConstructionComponentOutcome::ComponentChecked(checked) => Some(match &checked.report {
            ReportRef::Issuance(value) => ReportRef::Issuance(value),
            ReportRef::Movement(value) => ReportRef::Movement(value),
            ReportRef::Declaration(value) => ReportRef::Declaration(value),
        }),
        _ => None,
    };
    let retained_view = view.borrowed();
    make_answer(
        &view,
        retained_view,
        report,
        candidate,
        basis,
        charge.usage(),
        outcome,
    )
}

fn check_inner<'v, 'r, N: ConstructionProducerPort>(
    view: &RequestView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
    charge: &mut ConstructionCharge,
) -> Checked<CheckedConstructionComponent<'v, 'r, N>> {
    let intake = match view {
        RequestView::Issuance(value) => intent::check_issuance_intent(value, charge),
        RequestView::Movement(value) => intent::check_movement_intent(value, charge),
        RequestView::Declaration(value) => intent::check_declaration_intent(value, charge),
    };
    match intake.outcome() {
        RequestIntakeOutcome::Refused(reason) => {
            return Err(Failure::Refused(ConstructionComponentRefusal::Intake(
                *reason,
            )));
        }
        RequestIntakeOutcome::Need(reason) => {
            return Err(Failure::Need(ConstructionComponentNeed::Intake(*reason)));
        }
        RequestIntakeOutcome::IntentChecked(_) => {}
    }
    if matches!(view, RequestView::Issuance(value) if matches!(value.common.placement, Some(PlacementView::Intersection(_))))
        || matches!(view, RequestView::Movement(value) if matches!(value.common.placement, Some(PlacementView::Intersection(_))))
    {
        return Err(
            ConstructionComponentNeed::CarrierNotAdmitted(CarrierSubject::Intersection).into(),
        );
    }
    work(charge, 1)?;
    let bound = match view {
        RequestView::Issuance(_) => N::issuance_call_charge(),
        RequestView::Movement(_) => N::movement_call_charge(),
        RequestView::Declaration(_) => N::declaration_call_charge(),
    }
    .ok_or(ConstructionComponentNeed::UnavailableChargeBound(
        ReportSubject::ProducerCall,
    ))?;
    let reservation = charge.reserve_port(bound)?;
    let result = match (view, intake.outcome()) {
        (RequestView::Issuance(_), RequestIntakeOutcome::IntentChecked(validated)) => port
            .report_issuance(validated, candidate, basis)
            .map(ReportRef::Issuance),
        (RequestView::Movement(_), RequestIntakeOutcome::IntentChecked(validated)) => port
            .report_movement(validated, candidate, basis)
            .map(ReportRef::Movement),
        (RequestView::Declaration(_), RequestIntakeOutcome::IntentChecked(validated)) => port
            .report_declaration(validated, candidate, basis)
            .map(ReportRef::Declaration),
        _ => unreachable!("intake outcome was checked"),
    };
    charge.release_port(reservation)?;
    let report = result?;
    check_report(view, &report, candidate, basis, charge)?;
    Ok(CheckedConstructionComponent {
        intake,
        report,
        candidate,
        basis,
        admission,
    })
}

fn funding<'v, N: ConstructionNativeTypes>(
    view: &RequestView<'v, N>,
) -> Option<&'v intent::FundingView<'v, N>> {
    match view {
        RequestView::Issuance(value) => value.common.funding,
        RequestView::Movement(value) => value.common.funding,
        RequestView::Declaration(value) => value.funding,
    }
}

fn context<'v, N: ConstructionNativeTypes>(
    view: &RequestView<'v, N>,
) -> Option<&'v N::RequestedContext> {
    match view {
        RequestView::Issuance(value) => value.common.context,
        RequestView::Movement(value) => value.common.context,
        RequestView::Declaration(value) => value.context,
    }
}

fn destination<'v, N: ConstructionNativeTypes>(
    view: &RequestView<'v, N>,
) -> Option<&'v N::NativeSpendIntent> {
    match view {
        RequestView::Issuance(value) => value.common.destination,
        RequestView::Movement(value) => value.common.destination,
        RequestView::Declaration(value) => match &value.placement {
            DeclarationPlacementView::AtIssuance { destination, .. }
            | DeclarationPlacementView::OnPath { destination, .. } => *destination,
        },
    }
}

fn expected_primary<N: ConstructionNativeTypes>(
    view: &RequestView<'_, N>,
) -> Option<(OutputSubject, Role)> {
    match view {
        RequestView::Issuance(value) => value.issuing.map(|subject| (subject, Role::Issuing)),
        RequestView::Movement(value) => value.unit.map(|subject| (subject, Role::Unit)),
        RequestView::Declaration(value) => match &value.placement {
            DeclarationPlacementView::AtIssuance { issuing, .. } => {
                issuing.map(|subject| (subject, Role::Issuing))
            }
            DeclarationPlacementView::OnPath { unit, .. } => {
                unit.map(|subject| (subject, Role::Unit))
            }
        },
    }
}

fn expected_input<N: ConstructionNativeTypes>(
    view: &RequestView<'_, N>,
    index: usize,
) -> Option<(OutputSubject, Role)> {
    if index == 0 {
        return expected_primary(view);
    }
    funding(view)?
        .inputs?
        .get(index - 1)
        .copied()
        .map(|subject| (subject, Role::Funding))
}

fn expected_input_count<N: ConstructionNativeTypes>(view: &RequestView<'_, N>) -> Checked<usize> {
    funding(view)
        .and_then(|funding| funding.inputs)
        .and_then(|inputs| inputs.len().checked_add(1))
        .ok_or(ConstructionComponentNeed::UnrepresentableCharge(Dimension::WorkUnits).into())
}

fn check_report<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    report: &ReportRef<'_, N>,
    candidate: &N::Candidate,
    basis: &N::Basis,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    work(charge, 1)?;
    let body = report.body();
    visit(charge, 1)?;
    let operation = match view {
        RequestView::Issuance(_) => ReportOperation::Issuance,
        RequestView::Movement(_) => ReportOperation::Movement,
        RequestView::Declaration(_) => ReportOperation::Declaration,
    };
    visit(charge, 1)?;
    if body.operation != operation {
        return Err(inconsistent(ReportSubject::Operation));
    }
    visit(charge, 1)?;
    let requested_context = context(view).ok_or_else(|| missing(ReportSubject::Context))?;
    if !bounded_eq(
        requested_context,
        body.context,
        N::context_equality_bound(),
        ReportSubject::Context,
        N::same_context,
        charge,
    )? {
        return Err(inconsistent(ReportSubject::Context));
    }
    visit(charge, 2)?;
    let requested_funding = funding(view)
        .and_then(|value| value.association)
        .ok_or_else(|| missing(ReportSubject::Funding))?;
    if !bounded_eq(
        requested_funding,
        body.funding,
        N::funding_equality_bound(),
        ReportSubject::Funding,
        N::same_funding,
        charge,
    )? {
        return Err(inconsistent(ReportSubject::Funding));
    }
    check_placement(view, &body.placement, charge)?;
    if !bounded_eq(
        candidate,
        body.candidate,
        N::candidate_equality_bound(),
        ReportSubject::Candidate,
        N::same_candidate,
        charge,
    )? {
        return Err(inconsistent(ReportSubject::Candidate));
    }
    if !bounded_eq(
        basis,
        body.basis,
        N::basis_equality_bound(),
        ReportSubject::Basis,
        N::same_basis,
        charge,
    )? {
        return Err(inconsistent(ReportSubject::Basis));
    }
    check_inputs(view, body, charge)?;
    let unit_position = check_outputs(view, body, report, charge)?;
    check_declarations(view, body, charge)?;
    check_carrier(view, report, unit_position, charge)?;
    check_issuance_credits(view, body, report, charge)?;
    check_amounts(view, body, charge)?;
    for row in body.inputs {
        visit(charge, 2)?;
        let _ = (
            row.branch_evidence.is_some(),
            row.availability_evidence.is_some(),
        );
    }
    for row in body.issuance_credits {
        visit(charge, 1)?;
        let _ = row.authorization.is_some();
    }
    for row in body.obligations {
        visit(charge, 2)?;
        let _ = (row.kind, row.subject.is_some());
    }
    Ok(())
}

fn check_placement<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    actual: &ReportedPlacement<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    visit(charge, 1)?;
    match (view, actual) {
        (RequestView::Issuance(value), ReportedPlacement::OutsideLineage)
            if matches!(value.common.placement, Some(PlacementView::OutsideLineage)) =>
        {
            Ok(())
        }
        (RequestView::Movement(value), ReportedPlacement::OutsideLineage)
            if matches!(value.common.placement, Some(PlacementView::OutsideLineage)) =>
        {
            Ok(())
        }
        (RequestView::Declaration(value), ReportedPlacement::AtIssuance(actual)) => {
            if let DeclarationPlacementView::AtIssuance {
                intent: Some(expected),
                ..
            } = &value.placement
                && bounded_eq(
                    *expected,
                    *actual,
                    N::issuance_equality_bound(),
                    ReportSubject::Placement,
                    N::same_issuance,
                    charge,
                )?
            {
                return Ok(());
            }
            Err(inconsistent(ReportSubject::Placement))
        }
        (
            RequestView::Declaration(value),
            ReportedPlacement::OnPath {
                token,
                issuance,
                spend,
                destination,
            },
        ) => {
            if let DeclarationPlacementView::OnPath {
                asset: Some(asset),
                issuance: Some(issued),
                unit: Some(unit),
                destination: Some(target),
            } = &value.placement
            {
                visit(charge, 32)?;
                if !same_asset(*asset, *token, charge)? {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                visit(charge, 32)?;
                if !same_transaction(*issued, *issuance, charge)? {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                visit(charge, 40)?;
                if !same_subject(*unit, *spend, charge)? {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                if bounded_eq(
                    *target,
                    *destination,
                    N::spend_equality_bound(),
                    ReportSubject::Placement,
                    N::same_spend,
                    charge,
                )? {
                    return Ok(());
                }
            }
            Err(inconsistent(ReportSubject::Placement))
        }
        _ => Err(inconsistent(ReportSubject::Placement)),
    }
}

fn check_inputs<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    work(charge, 1)?;
    let expected_count = expected_input_count(view)?;
    for (index, row) in body.inputs.iter().enumerate() {
        visit(charge, 49)?;
        // A physical outpoint and a native row position may each occur only once (´constr:pccheck:associations´).
        for earlier in &body.inputs[..index] {
            work(charge, 40)?;
            if row.subject == earlier.subject {
                return Err(inconsistent(ReportSubject::Input(index)));
            }
            work(charge, 8)?;
            if row.native_position == earlier.native_position {
                return Err(inconsistent(ReportSubject::Input(index)));
            }
        }
        let mut matched = false;
        for expected_index in 0..expected_count {
            work(charge, 1)?;
            let (subject, role) = expected_input(view, expected_index)
                .ok_or_else(|| missing(ReportSubject::Input(expected_index)))?;
            work(charge, 40)?;
            if row.subject == subject {
                work(charge, 1)?;
                if row.role != role {
                    return Err(inconsistent(ReportSubject::Input(index)));
                }
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(inconsistent(ReportSubject::Input(index)));
        }
    }
    for expected_index in 0..expected_count {
        work(charge, 1)?;
        let (subject, role) =
            expected_input(view, expected_index).ok_or_else(|| missing(ReportSubject::Inputs))?;
        let mut found = false;
        for (index, row) in body.inputs.iter().enumerate() {
            visit(charge, 41)?;
            if same_subject(subject, row.subject, charge)? {
                work(charge, 1)?;
                if row.role != role {
                    return Err(inconsistent(ReportSubject::Input(index)));
                }
                found = true;
                break;
            }
        }
        if !found {
            return Err(inconsistent(ReportSubject::Inputs));
        }
    }
    Ok(())
}

fn claimed_unit_asset<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    report: &ReportRef<'_, N>,
) -> Option<NativeAsset> {
    match (view, report) {
        (RequestView::Issuance(_), ReportRef::Issuance(value)) => Some(value.carrier.claimed_asset),
        (RequestView::Movement(value), ReportRef::Movement(_)) => value.asset,
        (RequestView::Declaration(value), ReportRef::Declaration(report)) => {
            match (&value.placement, &report.carrier) {
                (
                    DeclarationPlacementView::AtIssuance { .. },
                    DeclarationCarrier::AtIssuance(carrier),
                ) => Some(carrier.claimed_asset),
                (DeclarationPlacementView::OnPath { asset, .. }, DeclarationCarrier::OnPath(_)) => {
                    *asset
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn check_outputs<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    report: &ReportRef<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<u64> {
    visit(charge, 32)?;
    let asset =
        claimed_unit_asset(view, report).ok_or_else(|| inconsistent(ReportSubject::Placement))?;
    work(charge, 1)?;
    let requested_destination = destination(view).ok_or_else(|| missing(ReportSubject::Outputs))?;
    work(charge, 1)?;
    let funding = funding(view).ok_or_else(|| missing(ReportSubject::Funding))?;
    visit(charge, 32)?;
    let fee_asset = funding
        .fee_asset
        .ok_or_else(|| missing(ReportSubject::Fee))?;
    work(charge, 1)?;
    let permitted_change = funding
        .change
        .ok_or_else(|| missing(ReportSubject::Outputs))?;
    let mut unit = None;
    for (index, row) in body.outputs.iter().enumerate() {
        visit(charge, 8 + 1 + 32 + 2)?;
        for earlier in &body.outputs[..index] {
            work(charge, 8)?;
            if row.position == earlier.position {
                return Err(inconsistent(ReportSubject::Output(row.position)));
            }
        }
        match &row.role {
            OutputRole::Unit { destination } => {
                if unit.replace(row.position).is_some() {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
                if !row.explicit_asset
                    || !row.explicit_value
                    || !same_asset(row.asset, asset, charge)?
                    || !one(charge, row.amount, ReportSubject::Output(row.position))?
                {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
                if !bounded_eq(
                    requested_destination,
                    *destination,
                    N::spend_equality_bound(),
                    ReportSubject::Output(row.position),
                    N::same_spend,
                    charge,
                )? {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
            }
            OutputRole::Change { destination } => {
                let mut permitted = false;
                for change in permitted_change {
                    visit(charge, 1)?;
                    let Some(change_asset) = change.asset else {
                        continue;
                    };
                    visit(charge, 32)?;
                    if same_asset(row.asset, change_asset, charge)? {
                        let Some(expected_destination) = change.destination else {
                            continue;
                        };
                        if bounded_eq(
                            expected_destination,
                            *destination,
                            N::spend_equality_bound(),
                            ReportSubject::Output(row.position),
                            N::same_spend,
                            charge,
                        )? {
                            permitted = true;
                            break;
                        }
                    }
                }
                if !permitted {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
            }
            OutputRole::Fee => {
                if !same_asset(row.asset, fee_asset, charge)? {
                    return Err(inconsistent(ReportSubject::Fee));
                }
            }
            OutputRole::Surplus { .. } | OutputRole::Handle => {
                return Err(inconsistent(ReportSubject::Output(row.position)));
            }
            OutputRole::Declaration => {}
        }
    }
    unit.ok_or_else(|| inconsistent(ReportSubject::Outputs))
}

fn requested_declaration<N: ConstructionNativeTypes>(
    view: &RequestView<'_, N>,
) -> Option<([u8; 32], FamilyVersion)> {
    match view {
        RequestView::Issuance(value) => value
            .common
            .declaration
            .and_then(|declaration| Some((declaration.word?, declaration.version?))),
        RequestView::Movement(value) => value
            .common
            .declaration
            .and_then(|declaration| Some((declaration.word?, declaration.version?))),
        RequestView::Declaration(value) => Some((value.word?, value.version?)),
    }
}

fn check_declarations<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    visit(charge, 1)?;
    let requested = requested_declaration(view);
    if requested.is_some() {
        visit(charge, 32 + 24)?;
    }
    let mut output_position = None;
    let mut output_count = 0usize;
    for row in body.outputs {
        visit(charge, 1)?;
        if matches!(row.role, OutputRole::Declaration) {
            work(charge, 8)?;
            output_count = output_count.checked_add(1).ok_or(
                ConstructionComponentNeed::UnrepresentableCharge(Dimension::WorkUnits),
            )?;
            output_position = Some(row.position);
        }
    }
    match requested {
        None => {
            if output_count != 0 || !body.declarations.entries.is_empty() {
                return Err(inconsistent(ReportSubject::Declarations));
            }
        }
        Some((word, version)) => {
            if output_count != 1 || body.declarations.entries.len() != 1 {
                return Err(inconsistent(ReportSubject::Declarations));
            }
            let entry = &body.declarations.entries[0];
            visit(charge, 32 + 24 + 8)?;
            work(charge, 8)?;
            if !same_word(&entry.word, &word, charge)?
                || !same_version(entry.version, version, charge)?
                || Some(entry.output_position) != output_position
            {
                return Err(inconsistent(ReportSubject::Declaration(0)));
            }
            for _ in entry.affected_paths {
                visit(charge, 1)?;
            }
        }
    }
    Ok(())
}

fn check_issuance_section<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    carrier: &IssuanceSection<'_, N>,
    unit_position: u64,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    visit(charge, 1 + 40 + 32 + 32 + 2 + 1 + 32 + 8)?;
    visit(charge, 40 + 32)?;
    let (issuing, contract) = match view {
        RequestView::Issuance(value) => (value.issuing, value.contract_field),
        RequestView::Declaration(value) => match &value.placement {
            DeclarationPlacementView::AtIssuance {
                issuing,
                contract_field,
                ..
            } => (*issuing, *contract_field),
            _ => return Err(inconsistent(ReportSubject::Issuance)),
        },
        RequestView::Movement(_) => return Err(inconsistent(ReportSubject::Issuance)),
    };
    let issuing = issuing.ok_or_else(|| missing(ReportSubject::Issuance))?;
    let contract = contract.ok_or_else(|| missing(ReportSubject::Issuance))?;
    if !carrier.ordinary_input
        || !same_subject(carrier.issuing, issuing, charge)?
        || !same_word(&carrier.contract, contract, charge)?
        || !same_word(&carrier.nonce, &[0; 32], charge)?
        || !carrier.explicit_asset
        || !carrier.explicit_value
        || !one(charge, carrier.issued_amount, ReportSubject::Issuance)?
        || !carrier.null_reissuance_token
    {
        return Err(inconsistent(ReportSubject::Issuance));
    }
    work(charge, 8)?;
    if carrier.unit_position != unit_position {
        return Err(inconsistent(ReportSubject::Issuance));
    }
    Ok(())
}

fn check_movement_section<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    carrier: &MovementSection<'_, N>,
    unit_position: u64,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    visit(charge, 32 + 32 + 40 + 8)?;
    visit(charge, 32 + 32 + 40)?;
    let (asset, issuance, consumed) = match view {
        RequestView::Movement(value) => (value.asset, value.issuance, value.unit),
        RequestView::Declaration(value) => match &value.placement {
            DeclarationPlacementView::OnPath {
                asset,
                issuance,
                unit,
                ..
            } => (*asset, *issuance, *unit),
            _ => return Err(inconsistent(ReportSubject::Movement)),
        },
        RequestView::Issuance(_) => return Err(inconsistent(ReportSubject::Movement)),
    };
    if !same_asset(
        carrier.asset,
        asset.ok_or_else(|| missing(ReportSubject::Movement))?,
        charge,
    )? || !same_transaction(
        carrier.issuance,
        issuance.ok_or_else(|| missing(ReportSubject::Movement))?,
        charge,
    )? || !same_subject(
        carrier.consumed,
        consumed.ok_or_else(|| missing(ReportSubject::Movement))?,
        charge,
    )? {
        return Err(inconsistent(ReportSubject::Movement));
    }
    work(charge, 8)?;
    if carrier.successor_position != unit_position {
        return Err(inconsistent(ReportSubject::Movement));
    }
    let mut matched_unit = false;
    for (index, row) in body.inputs.iter().enumerate() {
        visit(charge, 40 + 1 + 32 + 2 + 1)?;
        if same_subject(row.subject, carrier.consumed, charge)? {
            if row.role != Role::Unit
                || !row.explicit_asset
                || !row.explicit_value
                || !same_asset(row.asset, carrier.asset, charge)?
                || !one(charge, row.amount, ReportSubject::Input(index))?
            {
                return Err(inconsistent(ReportSubject::Input(index)));
            }
            matched_unit = true;
            break;
        }
    }
    if !matched_unit {
        return Err(inconsistent(ReportSubject::Movement));
    }
    Ok(())
}

fn check_carrier<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    report: &ReportRef<'_, N>,
    unit_position: u64,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    match report {
        ReportRef::Issuance(value) => {
            check_issuance_section(view, &value.carrier, unit_position, charge)
        }
        ReportRef::Movement(value) => {
            check_movement_section(view, &value.body, &value.carrier, unit_position, charge)
        }
        ReportRef::Declaration(value) => match &value.carrier {
            DeclarationCarrier::AtIssuance(carrier) => {
                check_issuance_section(view, carrier, unit_position, charge)
            }
            DeclarationCarrier::OnPath(carrier) => {
                check_movement_section(view, &value.body, carrier, unit_position, charge)
            }
        },
    }
}

fn requested_issuance_credit<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    report: &ReportRef<'_, N>,
) -> Option<(OutputSubject, NativeAsset)> {
    match (view, report) {
        (RequestView::Issuance(value), ReportRef::Issuance(report)) => {
            Some((value.issuing?, report.carrier.claimed_asset))
        }
        (RequestView::Declaration(value), ReportRef::Declaration(report)) => {
            match (&value.placement, &report.carrier) {
                (
                    DeclarationPlacementView::AtIssuance { issuing, .. },
                    DeclarationCarrier::AtIssuance(carrier),
                ) => Some(((*issuing)?, carrier.claimed_asset)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn check_issuance_credits<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    report: &ReportRef<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    visit(charge, 1)?;
    let expected = requested_issuance_credit(view, report);
    if expected.is_some() {
        visit(charge, 40 + 32)?;
    }
    let mut matched = false;
    for (index, row) in body.issuance_credits.iter().enumerate() {
        visit(charge, 40 + 32 + 2 + 1)?;
        for earlier in &body.issuance_credits[..index] {
            visit(charge, 40 + 32)?;
            if same_subject(row.issuing, earlier.issuing, charge)?
                && same_asset(row.asset, earlier.asset, charge)?
            {
                return Err(inconsistent(ReportSubject::IssuanceCredit(index)));
            }
        }
        if let Some((subject, asset)) = expected
            && same_subject(row.issuing, subject, charge)?
        {
            if matched
                || !same_asset(row.asset, asset, charge)?
                || !row.explicit_asset
                || !row.explicit_value
                || !one(charge, row.amount, ReportSubject::IssuanceCredit(index))?
            {
                return Err(inconsistent(ReportSubject::IssuanceCredit(index)));
            }
            matched = true;
        }
    }
    if expected.is_some() && !matched {
        return Err(inconsistent(ReportSubject::Credits));
    }
    Ok(())
}

struct ReportAmounts<'a, N: ConstructionReportTypes> {
    body: &'a ReportBody<'a, N>,
}

impl<'a, N: ConstructionReportTypes> AmountRows<'a> for ReportAmounts<'a, N> {
    fn row_count(&self) -> Result<usize, ChargeFault> {
        self.body
            .inputs
            .len()
            .checked_add(self.body.issuance_credits.len())
            .and_then(|n| n.checked_add(self.body.outputs.len()))
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))
    }

    fn row_at(&self, index: usize) -> AmountRow<'a> {
        if let Some(row) = self.body.inputs.get(index) {
            return AmountRow {
                asset: row.asset,
                amount: row.amount.unwrap(),
                credit: true,
            };
        }
        let index = index - self.body.inputs.len();
        if let Some(row) = self.body.issuance_credits.get(index) {
            return AmountRow {
                asset: row.asset,
                amount: row.amount.unwrap(),
                credit: true,
            };
        }
        let row = &self.body.outputs[index - self.body.issuance_credits.len()];
        AmountRow {
            asset: row.asset,
            amount: row.amount.unwrap(),
            credit: false,
        }
    }
}

impl<'a, N: ConstructionReportTypes> FeeRows<'a> for ReportAmounts<'a, N> {
    fn fee_count(&self) -> usize {
        self.body.outputs.len()
    }

    fn fee_at(&self, index: usize) -> FeeRow<'a> {
        let row = &self.body.outputs[index];
        FeeRow {
            amount: row.amount.unwrap(),
            fee: matches!(row.role, OutputRole::Fee),
        }
    }
}

fn check_amounts<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    body: &ReportBody<'_, N>,
    charge: &mut ConstructionCharge,
) -> Checked<()> {
    // Validate optional magnitudes before passing an infallible row projection to shared arithmetic (´constr:pccheck:balance´).
    for (index, row) in body.inputs.iter().enumerate() {
        visit(charge, 1)?;
        let amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::Input(index)))?;
        visit(charge, amount.as_bytes().len())?;
    }
    for (index, row) in body.issuance_credits.iter().enumerate() {
        visit(charge, 1)?;
        let amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::IssuanceCredit(index)))?;
        visit(charge, amount.as_bytes().len())?;
    }
    for row in body.outputs {
        visit(charge, 1)?;
        let amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::Output(row.position)))?;
        visit(charge, amount.as_bytes().len())?;
    }
    let rows = ReportAmounts { body };
    work(charge, 1)?;
    let fee_ceiling = funding(view)
        .and_then(|value| value.maximum_fee)
        .ok_or_else(|| missing(ReportSubject::Fee))?;
    visit(charge, fee_ceiling.as_bytes().len())?;
    match fee_ordering(&rows, fee_ceiling, charge)? {
        Ordering::Greater => return Err(inconsistent(ReportSubject::Fee)),
        Ordering::Less | Ordering::Equal => {}
    }
    match amounts::check_balance(&rows, charge) {
        Ok(()) => Ok(()),
        Err(AmountFault::Charge(fault)) => Err(fault.into()),
        Err(AmountFault::InsufficientFunds(asset)) => {
            Err(ConstructionComponentNeed::InsufficientFunds(asset).into())
        }
        Err(AmountFault::Surplus(asset)) => Err(inconsistent(ReportSubject::Balance(asset))),
    }
}

#[cfg(test)]
mod tests;
