//! Component consistency over genuine intake and a typed report (´alg:pccheck:sequence´).

use core::cmp::Ordering;
use core::ptr;
use elements_oracle::border::FamilyVersion;
use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::amounts::{
    self, AmountFault, AmountRow, AmountRows, FeeRow, FeeRows, UnsignedMagnitude, amount_eq,
    asset_eq, fee_ordering,
};
use crate::intent::{
    self, ConstructionNativeTypes, DeclarationPlacementView, PlacementView, RequestIntakeOutcome,
    RequestView, Role, SuppliedDeclarationView, SuppliedIssuanceView, SuppliedMovementView,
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

fn inconsistent(subject: ReportSubject) -> Failure {
    Failure::Refused(ConstructionComponentRefusal::InconsistentReport(subject))
}

fn missing(subject: ReportSubject) -> Failure {
    Failure::Need(ConstructionComponentNeed::MissingEvidence(subject))
}

fn bounded_eq<T>(left: &T, right: &T, compare: impl FnOnce(&T, &T) -> bool) -> bool {
    compare(left, right)
}
fn same_subject(left: OutputSubject, right: OutputSubject) -> bool {
    left == right
}
fn same_transaction(left: TransactionId, right: TransactionId) -> bool {
    left == right
}
fn same_word(left: &[u8; 32], right: &[u8; 32]) -> bool {
    left == right
}
fn same_version(left: FamilyVersion, right: FamilyVersion) -> bool {
    left == right
}
fn same_asset(left: NativeAsset, right: NativeAsset) -> bool {
    asset_eq(left, right)
}
fn one(amount: Option<UnsignedMagnitude<'_>>, subject: ReportSubject) -> Checked<bool> {
    let amount = amount.ok_or_else(|| missing(subject))?;
    Ok(amount_eq(amount, UnsignedMagnitude::from_bytes(&[1])))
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
    outcome: ConstructionComponentOutcome<'v, 'r, N>,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    let answer = ConstructionComponentAnswer {
        view: retained_view,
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
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Issuance(view),
        candidate,
        basis,
        port,
        admission,
    )
}

pub fn check_movement_component<'v, 'r, N: ConstructionProducerPort>(
    view: &'v SuppliedMovementView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Movement(view),
        candidate,
        basis,
        port,
        admission,
    )
}

pub fn check_declaration_component<'v, 'r, N: ConstructionProducerPort>(
    view: &'v SuppliedDeclarationView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    check(
        RequestView::Declaration(view),
        candidate,
        basis,
        port,
        admission,
    )
}

fn check<'v, 'r, N: ConstructionProducerPort>(
    view: RequestView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
) -> ConstructionComponentAnswer<'v, 'r, N> {
    let result = check_inner(&view, candidate, basis, port, admission);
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
    make_answer(&view, retained_view, report, candidate, basis, outcome)
}
fn check_inner<'v, 'r, N: ConstructionProducerPort>(
    view: &RequestView<'v, N>,
    candidate: &'v N::Candidate,
    basis: &'v N::Basis,
    port: &'r mut N,
    admission: ProducerAdmission<'v, N::Admission>,
) -> Checked<CheckedConstructionComponent<'v, 'r, N>> {
    let intake = match view {
        RequestView::Issuance(value) => intent::check_issuance_intent(value),
        RequestView::Movement(value) => intent::check_movement_intent(value),
        RequestView::Declaration(value) => intent::check_declaration_intent(value),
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
    let report = match (view, intake.outcome()) {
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
    }?;
    check_report(view, &report, candidate, basis)?;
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
        .map(|inputs| inputs.len() + 1)
        .ok_or_else(|| missing(ReportSubject::Inputs))
}

fn check_report<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    report: &ReportRef<'_, N>,
    candidate: &N::Candidate,
    basis: &N::Basis,
) -> Checked<()> {
    let body = report.body();
    let operation = match view {
        RequestView::Issuance(_) => ReportOperation::Issuance,
        RequestView::Movement(_) => ReportOperation::Movement,
        RequestView::Declaration(_) => ReportOperation::Declaration,
    };
    if body.operation != operation {
        return Err(inconsistent(ReportSubject::Operation));
    }
    let requested_context = context(view).ok_or_else(|| missing(ReportSubject::Context))?;
    if !bounded_eq(requested_context, body.context, N::same_context) {
        return Err(inconsistent(ReportSubject::Context));
    }
    let requested_funding = funding(view)
        .and_then(|value| value.association)
        .ok_or_else(|| missing(ReportSubject::Funding))?;
    if !bounded_eq(requested_funding, body.funding, N::same_funding) {
        return Err(inconsistent(ReportSubject::Funding));
    }
    check_placement(view, &body.placement)?;
    if !bounded_eq(candidate, body.candidate, N::same_candidate) {
        return Err(inconsistent(ReportSubject::Candidate));
    }
    if !bounded_eq(basis, body.basis, N::same_basis) {
        return Err(inconsistent(ReportSubject::Basis));
    }
    check_inputs(view, body)?;
    let unit_position = check_outputs(view, body, report)?;
    check_declarations(view, body)?;
    check_carrier(view, report, unit_position)?;
    check_issuance_credits(view, body, report)?;
    check_amounts(view, body)?;
    for row in body.inputs {
        let _ = (
            row.branch_evidence.is_some(),
            row.availability_evidence.is_some(),
        );
    }
    for row in body.issuance_credits {
        let _ = row.authorization.is_some();
    }
    for row in body.obligations {
        let _ = (row.kind, row.subject.is_some());
    }
    Ok(())
}

fn check_placement<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    actual: &ReportedPlacement<'_, N>,
) -> Checked<()> {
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
                && bounded_eq(*expected, *actual, N::same_issuance)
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
                if !same_asset(*asset, *token) {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                if !same_transaction(*issued, *issuance) {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                if !same_subject(*unit, *spend) {
                    return Err(inconsistent(ReportSubject::Placement));
                }
                if bounded_eq(*target, *destination, N::same_spend) {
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
) -> Checked<()> {
    let expected_count = expected_input_count(view)?;
    for (index, row) in body.inputs.iter().enumerate() {
        // A physical outpoint and a native row position may each occur only once (´constr:pccheck:associations´).
        for earlier in &body.inputs[..index] {
            if row.subject == earlier.subject {
                return Err(inconsistent(ReportSubject::Input(index)));
            }
            if row.native_position == earlier.native_position {
                return Err(inconsistent(ReportSubject::Input(index)));
            }
        }
        let mut matched = false;
        for expected_index in 0..expected_count {
            let (subject, role) = expected_input(view, expected_index)
                .ok_or_else(|| missing(ReportSubject::Input(expected_index)))?;
            if row.subject == subject {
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
        let (subject, role) =
            expected_input(view, expected_index).ok_or_else(|| missing(ReportSubject::Inputs))?;
        let mut found = false;
        for (index, row) in body.inputs.iter().enumerate() {
            if same_subject(subject, row.subject) {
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
) -> Checked<u64> {
    let asset =
        claimed_unit_asset(view, report).ok_or_else(|| inconsistent(ReportSubject::Placement))?;
    let requested_destination = destination(view).ok_or_else(|| missing(ReportSubject::Outputs))?;
    let funding = funding(view).ok_or_else(|| missing(ReportSubject::Funding))?;
    let fee_asset = funding
        .fee_asset
        .ok_or_else(|| missing(ReportSubject::Fee))?;
    let permitted_change = funding
        .change
        .ok_or_else(|| missing(ReportSubject::Outputs))?;
    let mut unit = None;
    for (index, row) in body.outputs.iter().enumerate() {
        for earlier in &body.outputs[..index] {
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
                    || !same_asset(row.asset, asset)
                    || !one(row.amount, ReportSubject::Output(row.position))?
                {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
                if !bounded_eq(requested_destination, *destination, N::same_spend) {
                    return Err(inconsistent(ReportSubject::Output(row.position)));
                }
            }
            OutputRole::Change { destination } => {
                let mut permitted = false;
                for change in permitted_change {
                    let Some(change_asset) = change.asset else {
                        continue;
                    };
                    if same_asset(row.asset, change_asset) {
                        let Some(expected_destination) = change.destination else {
                            continue;
                        };
                        if bounded_eq(expected_destination, *destination, N::same_spend) {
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
                if !same_asset(row.asset, fee_asset) {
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
) -> Checked<()> {
    let requested = requested_declaration(view);
    let mut output_position = None;
    let mut output_count = 0usize;
    for row in body.outputs {
        if matches!(row.role, OutputRole::Declaration) {
            output_count += 1;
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
            if !same_word(&entry.word, &word)
                || !same_version(entry.version, version)
                || Some(entry.output_position) != output_position
            {
                return Err(inconsistent(ReportSubject::Declaration(0)));
            }
            for _ in entry.affected_paths {}
        }
    }
    Ok(())
}

fn check_issuance_section<N: ConstructionReportTypes>(
    view: &RequestView<'_, N>,
    carrier: &IssuanceSection<'_, N>,
    unit_position: u64,
) -> Checked<()> {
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
        || !same_subject(carrier.issuing, issuing)
        || !same_word(&carrier.contract, contract)
        || !same_word(&carrier.nonce, &[0; 32])
        || !carrier.explicit_asset
        || !carrier.explicit_value
        || !one(carrier.issued_amount, ReportSubject::Issuance)?
        || !carrier.null_reissuance_token
    {
        return Err(inconsistent(ReportSubject::Issuance));
    }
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
) -> Checked<()> {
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
    ) || !same_transaction(
        carrier.issuance,
        issuance.ok_or_else(|| missing(ReportSubject::Movement))?,
    ) || !same_subject(
        carrier.consumed,
        consumed.ok_or_else(|| missing(ReportSubject::Movement))?,
    ) {
        return Err(inconsistent(ReportSubject::Movement));
    }
    if carrier.successor_position != unit_position {
        return Err(inconsistent(ReportSubject::Movement));
    }
    let mut matched_unit = false;
    for (index, row) in body.inputs.iter().enumerate() {
        if same_subject(row.subject, carrier.consumed) {
            if row.role != Role::Unit
                || !row.explicit_asset
                || !row.explicit_value
                || !same_asset(row.asset, carrier.asset)
                || !one(row.amount, ReportSubject::Input(index))?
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
) -> Checked<()> {
    match report {
        ReportRef::Issuance(value) => check_issuance_section(view, &value.carrier, unit_position),
        ReportRef::Movement(value) => {
            check_movement_section(view, &value.body, &value.carrier, unit_position)
        }
        ReportRef::Declaration(value) => match &value.carrier {
            DeclarationCarrier::AtIssuance(carrier) => {
                check_issuance_section(view, carrier, unit_position)
            }
            DeclarationCarrier::OnPath(carrier) => {
                check_movement_section(view, &value.body, carrier, unit_position)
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
) -> Checked<()> {
    let expected = requested_issuance_credit(view, report);
    let mut matched = false;
    for (index, row) in body.issuance_credits.iter().enumerate() {
        for earlier in &body.issuance_credits[..index] {
            if same_subject(row.issuing, earlier.issuing) && same_asset(row.asset, earlier.asset) {
                return Err(inconsistent(ReportSubject::IssuanceCredit(index)));
            }
        }
        if let Some((subject, asset)) = expected
            && same_subject(row.issuing, subject)
        {
            if matched
                || !same_asset(row.asset, asset)
                || !row.explicit_asset
                || !row.explicit_value
                || !one(row.amount, ReportSubject::IssuanceCredit(index))?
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
    fn row_count(&self) -> u128 {
        self.body.inputs.len() as u128
            + self.body.issuance_credits.len() as u128
            + self.body.outputs.len() as u128
    }
    fn row_at(&self, index: u128) -> AmountRow<'a> {
        if index < self.body.inputs.len() as u128 {
            let row = &self.body.inputs[index as usize];
            return AmountRow {
                asset: row.asset,
                amount: row.amount.unwrap(),
                credit: true,
            };
        }
        let index = index - self.body.inputs.len() as u128;
        if index < self.body.issuance_credits.len() as u128 {
            let row = &self.body.issuance_credits[index as usize];
            return AmountRow {
                asset: row.asset,
                amount: row.amount.unwrap(),
                credit: true,
            };
        }
        let row = &self.body.outputs[(index - self.body.issuance_credits.len() as u128) as usize];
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
) -> Checked<()> {
    // Validate optional magnitudes before passing an infallible row projection to shared arithmetic (´constr:pccheck:balance´).
    for (index, row) in body.inputs.iter().enumerate() {
        let _amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::Input(index)))?;
    }
    for (index, row) in body.issuance_credits.iter().enumerate() {
        let _amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::IssuanceCredit(index)))?;
    }
    for row in body.outputs {
        let _amount = row
            .amount
            .ok_or_else(|| missing(ReportSubject::Output(row.position)))?;
    }
    let rows = ReportAmounts { body };
    let fee_ceiling = funding(view)
        .and_then(|value| value.maximum_fee)
        .ok_or_else(|| missing(ReportSubject::Fee))?;
    match fee_ordering(&rows, fee_ceiling) {
        Ordering::Greater => return Err(inconsistent(ReportSubject::Fee)),
        Ordering::Less | Ordering::Equal => {}
    }
    match amounts::check_balance(&rows) {
        Ok(()) => Ok(()),
        Err(AmountFault::InsufficientFunds(asset)) => {
            Err(ConstructionComponentNeed::InsufficientFunds(asset).into())
        }
        Err(AmountFault::Surplus(asset)) => Err(inconsistent(ReportSubject::Balance(asset))),
    }
}

#[cfg(test)]
mod tests;
