//! Focused conditional component checks (´verif:pccheck:boundary´).

use core::cell::Cell;
use elements_oracle::border::{Dimension, FamilyVersion, LocalCeilings};
use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::accounting::{ChargeFault, ConstructionCallCharge, ConstructionCharge};
use crate::amounts::UnsignedMagnitude;
use crate::intent::{
    CommonIntentView, ConstructionNativeTypes, DeclarationIntentView, DeclarationPlacementView,
    FundingView, PlacementView, RequestIntakeNeed, RequestIntakeRefusal, Role,
    SuppliedDeclarationView, SuppliedIssuanceView, SuppliedMovementView, ValidatedRequestIntent,
};

use super::super::port::ConstructionProducerPort;
use super::super::values::{
    ConstructionComponentNeed, ConstructionComponentOutcome, ConstructionComponentRefusal,
    ConstructionReportTypes, DeclarationCarrier, DeclarationEntry, DeclarationReport,
    DeclarationSection, InputCredit, IssuanceCredit, IssuanceReport, IssuanceSection,
    MovementReport, MovementSection, OutputDebit, OutputRole, ProducerAdmission, ReportBody,
    ReportOperation, ReportSubject, ReportedPlacement,
};
use super::{check_declaration_component, check_issuance_component, check_movement_component};

macro_rules! role {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        struct $name(u8);
    };
}
role!(Context);
role!(Spend);
role!(Funding);
role!(IssuanceIntent);
role!(LineageIntent);
role!(LineageConstants);
role!(Candidate);
role!(Basis);
role!(Output);
role!(Payload);
role!(Condition);
role!(Binding);
role!(Evidence);
role!(Locator);
role!(Admission);

thread_local! {
    static EQUALITY_BOUND: Cell<Option<usize>> = const { Cell::new(Some(1)) };
    static EQUALITY_CALLS: Cell<usize> = const { Cell::new(0) };
    static CALL_BOUND: Cell<Option<ConstructionCallCharge>> = const { Cell::new(Some(ConstructionCallCharge {
        input_bytes: 8, work_units: 8, temporary_bytes: 16, resident_bytes: 16, output_bytes: 16,
    })) };
}

fn equality_bound() -> Option<usize> {
    EQUALITY_BOUND.with(Cell::get)
}
fn equality<T: Eq>(a: &T, b: &T) -> bool {
    EQUALITY_CALLS.with(|count| count.set(count.get() + 1));
    a == b
}

struct FixturePort<'a> {
    issuance: Option<IssuanceReport<'a, FixturePort<'a>>>,
    movement: Option<MovementReport<'a, FixturePort<'a>>>,
    declaration: Option<DeclarationReport<'a, FixturePort<'a>>>,
    calls: Cell<usize>,
    need: Option<ConstructionComponentNeed>,
}

impl ConstructionNativeTypes for FixturePort<'_> {
    type RequestedContext = Context;
    type NativeSpendIntent = Spend;
    type FundingAssociation = Funding;
    type IssuanceIntent = IssuanceIntent;
    type LineageIntent = LineageIntent;
    type LineageConstants = LineageConstants;
}

impl ConstructionReportTypes for FixturePort<'_> {
    type Candidate = Candidate;
    type Basis = Basis;
    type Output = Output;
    type Payload = Payload;
    type SpendCondition = Condition;
    type BindingAssociation = Binding;
    type EvidenceSubject = Evidence;
    type LocatorAssociation = Locator;
    type Admission = Admission;

    fn context_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_context(a: &Context, b: &Context) -> bool {
        equality(a, b)
    }
    fn funding_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_funding(a: &Funding, b: &Funding) -> bool {
        equality(a, b)
    }
    fn spend_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_spend(a: &Spend, b: &Spend) -> bool {
        equality(a, b)
    }
    fn issuance_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_issuance(a: &IssuanceIntent, b: &IssuanceIntent) -> bool {
        equality(a, b)
    }
    fn candidate_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_candidate(a: &Candidate, b: &Candidate) -> bool {
        equality(a, b)
    }
    fn basis_equality_bound() -> Option<usize> {
        equality_bound()
    }
    fn same_basis(a: &Basis, b: &Basis) -> bool {
        equality(a, b)
    }
}

impl ConstructionProducerPort for FixturePort<'_> {
    fn issuance_call_charge() -> Option<ConstructionCallCharge> {
        CALL_BOUND.with(Cell::get)
    }
    fn movement_call_charge() -> Option<ConstructionCallCharge> {
        CALL_BOUND.with(Cell::get)
    }
    fn declaration_call_charge() -> Option<ConstructionCallCharge> {
        CALL_BOUND.with(Cell::get)
    }

    fn report_issuance<'r>(
        &'r mut self,
        _: &ValidatedRequestIntent<'_, Self>,
        _: &Candidate,
        _: &Basis,
    ) -> Result<&'r IssuanceReport<'r, Self>, ConstructionComponentNeed> {
        self.calls.set(self.calls.get() + 1);
        if let Some(need) = self.need {
            return Err(need);
        }
        self.issuance
            .as_ref()
            .ok_or(ConstructionComponentNeed::MissingProduction)
    }

    fn report_movement<'r>(
        &'r mut self,
        _: &ValidatedRequestIntent<'_, Self>,
        _: &Candidate,
        _: &Basis,
    ) -> Result<&'r MovementReport<'r, Self>, ConstructionComponentNeed> {
        self.calls.set(self.calls.get() + 1);
        if let Some(need) = self.need {
            return Err(need);
        }
        self.movement
            .as_ref()
            .ok_or(ConstructionComponentNeed::MissingProduction)
    }

    fn report_declaration<'r>(
        &'r mut self,
        _: &ValidatedRequestIntent<'_, Self>,
        _: &Candidate,
        _: &Basis,
    ) -> Result<&'r DeclarationReport<'r, Self>, ConstructionComponentNeed> {
        self.calls.set(self.calls.get() + 1);
        if let Some(need) = self.need {
            return Err(need);
        }
        self.declaration
            .as_ref()
            .ok_or(ConstructionComponentNeed::MissingProduction)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResultKind {
    Checked,
    Refused(ConstructionComponentRefusal),
    Need(ConstructionComponentNeed),
}

fn result<N: ConstructionReportTypes>(
    outcome: &ConstructionComponentOutcome<'_, '_, N>,
) -> ResultKind {
    match outcome {
        ConstructionComponentOutcome::ComponentChecked(_) => ResultKind::Checked,
        ConstructionComponentOutcome::ComponentRefused(reason) => ResultKind::Refused(*reason),
        ConstructionComponentOutcome::ComponentNeed(reason) => ResultKind::Need(*reason),
    }
}

fn ceilings() -> LocalCeilings {
    LocalCeilings {
        input_bytes: 100_000,
        work_units: 100_000,
        temporary_bytes: 100_000,
        resident_bytes: 100_000,
        output_bytes: 100_000,
    }
}

fn asset(value: u8) -> NativeAsset {
    NativeAsset::from_bytes([value; 32])
}
fn tx(value: u8) -> TransactionId {
    TransactionId::from_bytes([value; 32])
}
fn subject(value: u8) -> OutputSubject {
    OutputSubject::new(tx(value), u64::from(value))
}

#[derive(Clone, Copy)]
enum IssueAlter {
    None,
    MissingPrimary,
    BadVersion,
    RepeatedRole,
    Intersection,
    MissingIntersectionOperand,
    MissingProduction,
    PortNeed,
    PortUnsupported,
    Operation,
    Context,
    Funding,
    Placement,
    Candidate,
    Basis,
    InputSubject,
    InputRole,
    InputPosition,
    ExtraInput,
    MissingInput,
    UnitAsset,
    UnitAmount,
    Destination,
    DuplicateOutputPosition,
    ExtraDeclaration,
    FeeAsset,
    FeeAboveCeiling,
    DuplicateCredit,
    AdditionalCredit,
    NativeValiditySubject,
    MissingAmount,
    DebitShortage,
    OmittedChange,
    CrossAssetShortage,
    WideBalanced,
    WideImbalanced,
    ExtraOutput,
    WrongGrounds,
}

fn issue_case_with_charge(
    alter: IssueAlter,
    charge: &mut ConstructionCharge,
) -> (ResultKind, usize, u64, usize) {
    let context = Context(1);
    let funding = Funding(1);
    let spend = Spend(1);
    let candidate = Candidate(1);
    let basis = Basis(1);
    let condition = Condition(1);
    let output = Output(1);
    let locator = Locator(1);
    let evidence = Evidence(1);
    let other_context = Context(2);
    let other_funding = Funding(2);
    let other_spend = Spend(2);
    let other_candidate = Candidate(2);
    let other_basis = Basis(2);
    let request_limits = ceilings();
    let fee_asset = asset(2);
    let unit_asset = asset(3);
    let one = UnsignedMagnitude::from_bytes(&[1]);
    let two = UnsignedMagnitude::from_bytes(&[2]);
    let wide_credit = UnsignedMagnitude::from_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0]);
    let wide_change = UnsignedMagnitude::from_bytes(&[255; 8]);
    let wide_short_change =
        UnsignedMagnitude::from_bytes(&[255, 255, 255, 255, 255, 255, 255, 254]);
    let change_rows = [crate::intent::ChangeView {
        asset: Some(fee_asset),
        destination: Some(&spend),
    }];
    let unit_change_rows = [crate::intent::ChangeView {
        asset: Some(unit_asset),
        destination: Some(&spend),
    }];
    let position_funding = [subject(4)];
    let funding_view = FundingView {
        association: Some(&funding),
        inputs: Some(if matches!(alter, IssueAlter::InputPosition) {
            &position_funding
        } else {
            &[]
        }),
        fee_asset: Some(fee_asset),
        maximum_fee: Some(one),
        change: Some(if matches!(alter, IssueAlter::CrossAssetShortage) {
            &unit_change_rows
        } else if matches!(
            alter,
            IssueAlter::AdditionalCredit | IssueAlter::WideBalanced | IssueAlter::WideImbalanced
        ) {
            &change_rows
        } else {
            &[]
        }),
    };
    let declaration = DeclarationIntentView {
        word: Some([9; 32]),
        version: Some(FamilyVersion {
            major: 1,
            minor: 0,
            patch: 0,
        }),
    };
    let mut intersection = crate::intent::IntersectionView {
        intent: Some(&LineageIntent(1)),
        constants: Some(&LineageConstants(1)),
        handles: Some(&[]),
        sources: Some(&[]),
        selected_asset: Some(unit_asset),
        requested_asset: Some(unit_asset),
        fixed_deposit: Some(one),
        requested_deposit: Some(one),
        surplus: Some(&[]),
    };
    let mut view = SuppliedIssuanceView {
        common: CommonIntentView {
            context: Some(&context),
            destination: Some(&spend),
            funding: Some(&funding_view),
            placement: Some(PlacementView::OutsideLineage),
            declaration: None,
            limits: &request_limits,
        },
        issuing: Some(subject(1)),
        contract_field: Some(&[5; 32]),
    };
    if matches!(alter, IssueAlter::MissingIntersectionOperand) {
        intersection.constants = None;
    }
    match alter {
        IssueAlter::MissingPrimary => view.issuing = None,
        IssueAlter::BadVersion => view.common.declaration = Some(&declaration),
        IssueAlter::Intersection => {
            view.common.placement = Some(PlacementView::Intersection(Some(&intersection)))
        }
        IssueAlter::MissingIntersectionOperand => {
            view.common.placement = Some(PlacementView::Intersection(Some(&intersection)));
        }
        _ => {}
    }
    let mut inputs = vec![InputCredit {
        subject: subject(1),
        role: Role::Issuing,
        native_position: 0,
        asset: fee_asset,
        explicit_asset: true,
        explicit_value: true,
        amount: Some(one),
        spend_condition: &condition,
        binding: None,
        branch_evidence: None,
        availability_evidence: None,
    }];
    if matches!(alter, IssueAlter::RepeatedRole) {
        // The existing intake role scan sees the repeated funding subject.
        let repeated = [subject(1)];
        let mut modified_funding = funding_view;
        modified_funding.inputs = Some(&repeated);
        // Keep this case separate below to avoid lending a short local from the common fixture.
        let special = SuppliedIssuanceView {
            common: CommonIntentView {
                context: Some(&context),
                destination: Some(&spend),
                funding: Some(&modified_funding),
                placement: Some(PlacementView::OutsideLineage),
                declaration: None,
                limits: &request_limits,
            },
            issuing: Some(subject(1)),
            contract_field: Some(&[5; 32]),
        };
        let mut port = FixturePort {
            issuance: None,
            movement: None,
            declaration: None,
            calls: Cell::new(0),
            need: None,
        };
        let (outcome, usage) = {
            let answer = check_issuance_component(
                &special,
                &candidate,
                &basis,
                &mut port,
                ProducerAdmission::unadmitted(),
                charge,
            );
            (result(answer.outcome()), answer.usage().work_units)
        };
        return (outcome, port.calls.get(), usage, 0);
    }
    if matches!(alter, IssueAlter::InputSubject) {
        inputs[0].subject = subject(4);
    }
    if matches!(alter, IssueAlter::InputRole) {
        inputs[0].role = Role::Funding;
    }
    if matches!(alter, IssueAlter::InputPosition) {
        inputs.push(InputCredit {
            subject: subject(4),
            role: Role::Funding,
            native_position: 0,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            spend_condition: &condition,
            binding: None,
            branch_evidence: None,
            availability_evidence: None,
        });
    }
    if matches!(alter, IssueAlter::ExtraInput) {
        inputs.push(InputCredit {
            subject: subject(4),
            role: Role::Funding,
            native_position: 1,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            spend_condition: &condition,
            binding: None,
            branch_evidence: None,
            availability_evidence: None,
        });
    }
    if matches!(alter, IssueAlter::MissingInput) {
        inputs.clear();
    }
    if matches!(alter, IssueAlter::MissingAmount) {
        inputs[0].amount = None;
    }
    if matches!(alter, IssueAlter::DebitShortage) {
        inputs[0].amount = Some(UnsignedMagnitude::from_bytes(&[0]));
    }
    if matches!(
        alter,
        IssueAlter::OmittedChange | IssueAlter::CrossAssetShortage
    ) {
        inputs[0].amount = Some(two);
    }
    if matches!(alter, IssueAlter::WideBalanced | IssueAlter::WideImbalanced) {
        inputs[0].amount = Some(wide_credit);
    }
    let mut credits = vec![IssuanceCredit {
        issuing: subject(1),
        asset: unit_asset,
        explicit_asset: true,
        explicit_value: true,
        amount: Some(one),
        authorization: None,
    }];
    if matches!(alter, IssueAlter::DuplicateCredit) {
        credits.push(IssuanceCredit {
            issuing: subject(1),
            asset: unit_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            authorization: None,
        });
    }
    if matches!(alter, IssueAlter::AdditionalCredit) {
        credits.push(IssuanceCredit {
            issuing: subject(9),
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            authorization: Some(&evidence),
        });
    }
    let mut outputs = vec![
        OutputDebit {
            position: 0,
            role: OutputRole::Unit {
                destination: &spend,
            },
            asset: unit_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        },
        OutputDebit {
            position: 1,
            role: OutputRole::Fee,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        },
    ];
    if matches!(alter, IssueAlter::UnitAsset) {
        outputs[0].asset = fee_asset;
    }
    if matches!(alter, IssueAlter::UnitAmount) {
        outputs[0].amount = Some(UnsignedMagnitude::from_bytes(&[2]));
    }
    if matches!(alter, IssueAlter::Destination) {
        outputs[0].role = OutputRole::Unit {
            destination: &other_spend,
        };
    }
    if matches!(alter, IssueAlter::DuplicateOutputPosition) {
        outputs[1].position = 0;
    }
    if matches!(alter, IssueAlter::ExtraDeclaration) {
        outputs.push(OutputDebit {
            position: 2,
            role: OutputRole::Declaration,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    if matches!(alter, IssueAlter::FeeAsset) {
        outputs[1].asset = unit_asset;
    }
    if matches!(alter, IssueAlter::FeeAboveCeiling) {
        outputs[1].amount = Some(UnsignedMagnitude::from_bytes(&[2]));
    }
    if matches!(alter, IssueAlter::AdditionalCredit) {
        outputs.push(OutputDebit {
            position: 2,
            role: OutputRole::Change {
                destination: &spend,
            },
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    if matches!(
        alter,
        IssueAlter::CrossAssetShortage | IssueAlter::WideBalanced | IssueAlter::WideImbalanced
    ) {
        outputs.push(OutputDebit {
            position: 2,
            role: OutputRole::Change {
                destination: &spend,
            },
            asset: if matches!(alter, IssueAlter::CrossAssetShortage) {
                unit_asset
            } else {
                fee_asset
            },
            explicit_asset: true,
            explicit_value: true,
            amount: Some(match alter {
                IssueAlter::CrossAssetShortage => one,
                IssueAlter::WideBalanced => wide_change,
                IssueAlter::WideImbalanced => wide_short_change,
                _ => unreachable!(),
            }),
            output: &output,
        });
    }
    if matches!(alter, IssueAlter::ExtraOutput) {
        outputs.push(OutputDebit {
            position: 2,
            role: OutputRole::Handle,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    let native_obligations = [super::super::values::NativeObligation {
        kind: super::super::values::NativeObligationKind::Validity,
        subject: Some(&evidence),
    }];
    let mut body = ReportBody {
        operation: ReportOperation::Issuance,
        context: &context,
        funding: &funding,
        placement: ReportedPlacement::OutsideLineage,
        candidate: &candidate,
        basis: &basis,
        inputs: &inputs,
        issuance_credits: &credits,
        outputs: &outputs,
        declarations: DeclarationSection { entries: &[] },
        obligations: if matches!(alter, IssueAlter::NativeValiditySubject) {
            &native_obligations
        } else {
            &[]
        },
    };
    if matches!(alter, IssueAlter::Operation) {
        body.operation = ReportOperation::Movement;
    }
    if matches!(alter, IssueAlter::Context) {
        body.context = &other_context;
    }
    if matches!(alter, IssueAlter::Funding) {
        body.funding = &other_funding;
    }
    if matches!(alter, IssueAlter::Placement) {
        body.placement = ReportedPlacement::Intersection;
    }
    if matches!(alter, IssueAlter::Candidate) {
        body.candidate = &other_candidate;
    }
    if matches!(alter, IssueAlter::Basis) {
        body.basis = &other_basis;
    }
    let carrier = IssuanceSection {
        ordinary_input: true,
        issuing: subject(1),
        contract: [5; 32],
        nonce: [0; 32],
        explicit_asset: true,
        explicit_value: true,
        issued_amount: Some(one),
        null_reissuance_token: true,
        locator: &locator,
        claimed_asset: unit_asset,
        unit_position: 0,
    };
    let mut port = FixturePort {
        issuance: (!matches!(alter, IssueAlter::MissingProduction))
            .then_some(IssuanceReport { body, carrier }),
        movement: None,
        declaration: None,
        calls: Cell::new(0),
        need: match alter {
            IssueAlter::PortNeed => Some(ConstructionComponentNeed::MissingEvidence(
                ReportSubject::ProducerCall,
            )),
            IssueAlter::PortUnsupported => Some(ConstructionComponentNeed::CarrierNotAdmitted(
                super::super::values::CarrierSubject::UnsupportedReportedEffect(7),
            )),
            _ => None,
        },
    };
    let (outcome, usage, obligations) = {
        let answer = check_issuance_component(
            &view,
            &candidate,
            &basis,
            &mut port,
            ProducerAdmission::unadmitted(),
            charge,
        );
        if matches!(alter, IssueAlter::WrongGrounds) {
            let wrong_view = SuppliedIssuanceView {
                common: CommonIntentView {
                    context: Some(&context),
                    destination: Some(&spend),
                    funding: Some(&funding_view),
                    placement: Some(PlacementView::OutsideLineage),
                    declaration: None,
                    limits: &request_limits,
                },
                issuing: Some(subject(1)),
                contract_field: Some(&[5; 32]),
            };
            let usage = answer.usage();
            let outcome = answer.outcome;
            let report = match &outcome {
                ConstructionComponentOutcome::ComponentChecked(checked) => match &checked.report {
                    super::super::values::ReportRef::Issuance(value) => {
                        Some(super::super::values::ReportRef::Issuance(*value))
                    }
                    _ => None,
                },
                _ => None,
            };
            let _ = super::make_answer(
                &crate::intent::RequestView::Issuance(&view),
                crate::intent::RequestView::Issuance(&wrong_view),
                report,
                &candidate,
                &basis,
                usage,
                outcome,
            );
            return (ResultKind::Checked, 0, usage.work_units, 0);
        }
        let outcome = result(answer.outcome());
        let usage = answer.usage().work_units;
        let mut obligations = 0;
        if let ConstructionComponentOutcome::ComponentChecked(checked) = answer.outcome() {
            assert!(!checked.admission().is_admitted());
            assert!(core::ptr::eq(checked.candidate(), &candidate));
            assert!(core::ptr::eq(checked.basis(), &basis));
            obligations = checked.obligations().count();
            if matches!(alter, IssueAlter::NativeValiditySubject) {
                assert!(checked.obligations().any(|row| row.kind
                    == super::super::values::NativeObligationKind::Validity
                    && row.subject.is_some()));
            }
        }
        (outcome, usage, obligations)
    };
    (outcome, port.calls.get(), usage, obligations)
}

fn issue_case(alter: IssueAlter) -> (ResultKind, usize, u64, usize) {
    let mut charge = ConstructionCharge::new(ceilings());
    issue_case_with_charge(alter, &mut charge)
}

/// ´test:unit:boundary´
#[test]
fn boundary() {
    let (outcome, calls, _, obligations) = issue_case(IssueAlter::None);
    assert_eq!(outcome, ResultKind::Checked);
    assert_eq!(calls, 1);
    assert_eq!(obligations, 12);
    assert_eq!(
        issue_case(IssueAlter::MissingPrimary).0,
        ResultKind::Need(ConstructionComponentNeed::Intake(
            RequestIntakeNeed::MissingOperand(crate::intent::Field::Issuing)
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::BadVersion).0,
        ResultKind::Refused(ConstructionComponentRefusal::Intake(
            RequestIntakeRefusal::BadVersion
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::RepeatedRole).0,
        ResultKind::Refused(ConstructionComponentRefusal::Intake(
            RequestIntakeRefusal::ConflictingInputs(
                crate::intent::RoleOccurrence {
                    role: Role::Issuing,
                    index: 0
                },
                crate::intent::RoleOccurrence {
                    role: Role::Funding,
                    index: 0
                }
            )
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::MissingIntersectionOperand).0,
        ResultKind::Need(ConstructionComponentNeed::Intake(
            RequestIntakeNeed::MissingOperand(crate::intent::Field::LineageConstants)
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::Intersection).0,
        ResultKind::Need(ConstructionComponentNeed::CarrierNotAdmitted(
            super::super::values::CarrierSubject::Intersection
        ))
    );
    for alteration in [
        IssueAlter::MissingPrimary,
        IssueAlter::BadVersion,
        IssueAlter::RepeatedRole,
        IssueAlter::MissingIntersectionOperand,
        IssueAlter::Intersection,
    ] {
        assert_eq!(issue_case(alteration).1, 0);
    }
    assert_eq!(
        issue_case(IssueAlter::MissingProduction).0,
        ResultKind::Need(ConstructionComponentNeed::MissingProduction)
    );
    assert_eq!(
        issue_case(IssueAlter::PortNeed).0,
        ResultKind::Need(ConstructionComponentNeed::MissingEvidence(
            ReportSubject::ProducerCall
        ))
    );
    assert_eq!(movement_case(MoveAlter::None), (ResultKind::Checked, 1));
    assert_eq!(
        declaration_case(true, DeclAlter::None),
        (ResultKind::Checked, 1, 15)
    );
    assert_eq!(
        declaration_case(false, DeclAlter::None),
        (ResultKind::Checked, 1, 15)
    );
}

/// ´test:unit:reports´
#[test]
fn reports() {
    for (alteration, subject) in [
        (IssueAlter::Operation, ReportSubject::Operation),
        (IssueAlter::Context, ReportSubject::Context),
        (IssueAlter::Funding, ReportSubject::Funding),
        (IssueAlter::Placement, ReportSubject::Placement),
        (IssueAlter::Candidate, ReportSubject::Candidate),
        (IssueAlter::Basis, ReportSubject::Basis),
        (IssueAlter::InputSubject, ReportSubject::Input(0)),
        (IssueAlter::InputRole, ReportSubject::Input(0)),
        (IssueAlter::InputPosition, ReportSubject::Input(1)),
        (IssueAlter::ExtraInput, ReportSubject::Input(1)),
        (IssueAlter::MissingInput, ReportSubject::Inputs),
        (IssueAlter::UnitAsset, ReportSubject::Output(0)),
        (IssueAlter::UnitAmount, ReportSubject::Output(0)),
        (IssueAlter::Destination, ReportSubject::Output(0)),
        (
            IssueAlter::DuplicateOutputPosition,
            ReportSubject::Output(0),
        ),
        (IssueAlter::ExtraDeclaration, ReportSubject::Declarations),
        (IssueAlter::FeeAsset, ReportSubject::Fee),
        (
            IssueAlter::DuplicateCredit,
            ReportSubject::IssuanceCredit(1),
        ),
        (IssueAlter::ExtraOutput, ReportSubject::Output(2)),
    ] {
        assert_eq!(
            issue_case(alteration).0,
            ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(subject))
        );
    }
    assert_eq!(
        issue_case(IssueAlter::AdditionalCredit).0,
        ResultKind::Checked
    );
    assert_eq!(issue_case(IssueAlter::AdditionalCredit).3, 13);
    assert_eq!(
        issue_case(IssueAlter::NativeValiditySubject).0,
        ResultKind::Checked
    );
    assert_eq!(
        issue_case(IssueAlter::PortUnsupported).0,
        ResultKind::Need(ConstructionComponentNeed::CarrierNotAdmitted(
            super::super::values::CarrierSubject::UnsupportedReportedEffect(7)
        ))
    );
    for (alteration, subject) in [
        (MoveAlter::Operation, ReportSubject::Operation),
        (MoveAlter::CarrierAsset, ReportSubject::Movement),
        (MoveAlter::CarrierIssuance, ReportSubject::Movement),
        (MoveAlter::CarrierInput, ReportSubject::Movement),
        (MoveAlter::CarrierPosition, ReportSubject::Movement),
        (MoveAlter::UnitNotExplicit, ReportSubject::Output(0)),
        (MoveAlter::InputNotExplicit, ReportSubject::Input(0)),
        (MoveAlter::InputNotOne, ReportSubject::Input(0)),
        (MoveAlter::CreditSubstitution, ReportSubject::Input(0)),
        (MoveAlter::Surplus, ReportSubject::Output(1)),
        (MoveAlter::Handle, ReportSubject::Output(1)),
    ] {
        assert_eq!(
            movement_case(alteration).0,
            ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(subject))
        );
    }
    for (alteration, subject) in [
        (DeclAlter::PlacementIntent, ReportSubject::Placement),
        (DeclAlter::Word, ReportSubject::Declaration(0)),
        (DeclAlter::Version, ReportSubject::Declaration(0)),
        (DeclAlter::Position, ReportSubject::Declaration(0)),
        (DeclAlter::MissingOutput, ReportSubject::Declarations),
        (DeclAlter::MissingEntry, ReportSubject::Declarations),
        (DeclAlter::ExtraEntry, ReportSubject::Declarations),
        (DeclAlter::NonzeroNonce, ReportSubject::Issuance),
        (DeclAlter::DifferentContract, ReportSubject::Issuance),
        (DeclAlter::DifferentIssuing, ReportSubject::Issuance),
        (DeclAlter::DifferentUnitAsset, ReportSubject::Output(0)),
    ] {
        assert_eq!(
            declaration_case(true, alteration).0,
            ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(subject))
        );
    }
    assert_eq!(
        declaration_case(false, DeclAlter::DifferentCarrier).0,
        ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(
            ReportSubject::Movement
        ))
    );
    for alteration in [
        DeclAlter::PlacementToken,
        DeclAlter::PlacementIssuance,
        DeclAlter::PlacementSpend,
        DeclAlter::PlacementDestination,
    ] {
        assert_eq!(
            declaration_case(false, alteration).0,
            ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(
                ReportSubject::Placement
            ))
        );
    }
}

/// ´test:unit:amounts´
#[test]
fn amounts() {
    assert_eq!(
        issue_case(IssueAlter::FeeAboveCeiling).0,
        ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(
            ReportSubject::Fee
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::MissingAmount).0,
        ResultKind::Need(ConstructionComponentNeed::MissingEvidence(
            ReportSubject::Input(0)
        ))
    );
    assert_eq!(
        issue_case(IssueAlter::DebitShortage).0,
        ResultKind::Need(ConstructionComponentNeed::InsufficientFunds(asset(2)))
    );
    for alteration in [
        IssueAlter::OmittedChange,
        IssueAlter::CrossAssetShortage,
        IssueAlter::WideImbalanced,
    ] {
        assert_eq!(
            issue_case(alteration).0,
            ResultKind::Refused(ConstructionComponentRefusal::InconsistentReport(
                ReportSubject::Balance(asset(2))
            ))
        );
    }
    assert_eq!(issue_case(IssueAlter::WideBalanced).0, ResultKind::Checked);
    assert_eq!(
        movement_case(MoveAlter::MissingAmount).0,
        ResultKind::Need(ConstructionComponentNeed::MissingEvidence(
            ReportSubject::Input(0)
        ))
    );
    assert_eq!(
        movement_case(MoveAlter::Shortage).0,
        ResultKind::Need(ConstructionComponentNeed::InsufficientFunds(asset(3)))
    );
    assert_eq!(movement_case(MoveAlter::Padded).0, ResultKind::Checked);
    assert_eq!(movement_case(MoveAlter::Wide).0, ResultKind::Checked);
    let completed = movement_case_with_limits(MoveAlter::Wide, ceilings()).2;
    let mut rescan_limits = ceilings();
    rescan_limits.work_units = completed - 2;
    assert_eq!(
        movement_case_with_limits(MoveAlter::Wide, rescan_limits).0,
        ResultKind::Need(ConstructionComponentNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(
        declaration_case(true, DeclAlter::MissingAmount).0,
        ResultKind::Need(ConstructionComponentNeed::MissingEvidence(
            ReportSubject::Output(1)
        ))
    );
}

#[derive(Clone, Copy)]
enum MoveAlter {
    None,
    Operation,
    CarrierAsset,
    CarrierIssuance,
    CarrierInput,
    CarrierPosition,
    UnitNotExplicit,
    InputNotExplicit,
    InputNotOne,
    CreditSubstitution,
    Surplus,
    Handle,
    MissingAmount,
    Shortage,
    Padded,
    Wide,
}

fn movement_case_with_limits(alter: MoveAlter, limits: LocalCeilings) -> (ResultKind, usize, u64) {
    let context = Context(1);
    let funding = Funding(1);
    let spend = Spend(1);
    let candidate = Candidate(1);
    let basis = Basis(1);
    let condition = Condition(1);
    let output = Output(1);
    let request_limits = ceilings();
    let token = asset(3);
    let one = UnsignedMagnitude::from_bytes(&[1]);
    let zero = UnsignedMagnitude::from_bytes(&[0]);
    let padded = UnsignedMagnitude::from_bytes(&[0, 0, 1]);
    let mut wide_bytes = [0; 33];
    wide_bytes[32] = 1;
    let wide = UnsignedMagnitude::from_bytes(&wide_bytes);
    let funding_view = FundingView {
        association: Some(&funding),
        inputs: Some(&[]),
        fee_asset: Some(token),
        maximum_fee: Some(if matches!(alter, MoveAlter::Shortage) {
            one
        } else {
            zero
        }),
        change: Some(&[]),
    };
    let view = SuppliedMovementView {
        common: CommonIntentView {
            context: Some(&context),
            destination: Some(&spend),
            funding: Some(&funding_view),
            placement: Some(PlacementView::OutsideLineage),
            declaration: None,
            limits: &request_limits,
        },
        asset: Some(token),
        issuance: Some(tx(4)),
        unit: Some(subject(1)),
    };
    let input_amount = match alter {
        MoveAlter::MissingAmount => None,
        MoveAlter::InputNotOne | MoveAlter::CreditSubstitution => Some(zero),
        MoveAlter::Padded => Some(padded),
        MoveAlter::Wide => Some(wide),
        _ => Some(one),
    };
    let inputs = [InputCredit {
        subject: subject(1),
        role: Role::Unit,
        native_position: 0,
        asset: token,
        explicit_asset: !matches!(alter, MoveAlter::InputNotExplicit),
        explicit_value: true,
        amount: input_amount,
        spend_condition: &condition,
        binding: None,
        branch_evidence: None,
        availability_evidence: None,
    }];
    let mut outputs = vec![OutputDebit {
        position: 0,
        role: OutputRole::Unit {
            destination: &spend,
        },
        asset: token,
        explicit_asset: !matches!(alter, MoveAlter::UnitNotExplicit),
        explicit_value: true,
        amount: Some(one),
        output: &output,
    }];
    if matches!(alter, MoveAlter::Surplus | MoveAlter::Handle) {
        outputs.push(OutputDebit {
            position: 1,
            role: if matches!(alter, MoveAlter::Surplus) {
                OutputRole::Surplus {
                    destination: &spend,
                }
            } else {
                OutputRole::Handle
            },
            asset: token,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    if matches!(alter, MoveAlter::Shortage) {
        outputs.push(OutputDebit {
            position: 1,
            role: OutputRole::Fee,
            asset: token,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    let credits: Vec<_> = if matches!(alter, MoveAlter::CreditSubstitution) {
        vec![IssuanceCredit {
            issuing: subject(9),
            asset: token,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            authorization: None,
        }]
    } else {
        vec![]
    };
    let body = ReportBody {
        operation: if matches!(alter, MoveAlter::Operation) {
            ReportOperation::Issuance
        } else {
            ReportOperation::Movement
        },
        context: &context,
        funding: &funding,
        placement: ReportedPlacement::OutsideLineage,
        candidate: &candidate,
        basis: &basis,
        inputs: &inputs,
        issuance_credits: &credits,
        outputs: &outputs,
        declarations: DeclarationSection { entries: &[] },
        obligations: &[],
    };
    let carrier = MovementSection {
        asset: if matches!(alter, MoveAlter::CarrierAsset) {
            asset(4)
        } else {
            token
        },
        issuance: if matches!(alter, MoveAlter::CarrierIssuance) {
            tx(5)
        } else {
            tx(4)
        },
        consumed: if matches!(alter, MoveAlter::CarrierInput) {
            subject(5)
        } else {
            subject(1)
        },
        successor_position: if matches!(alter, MoveAlter::CarrierPosition) {
            1
        } else {
            0
        },
        path_evidence: None,
    };
    let mut port = FixturePort {
        issuance: None,
        movement: Some(MovementReport { body, carrier }),
        declaration: None,
        calls: Cell::new(0),
        need: None,
    };
    let mut charge = ConstructionCharge::new(limits);
    let (outcome, usage) = {
        let answer = check_movement_component(
            &view,
            &candidate,
            &basis,
            &mut port,
            ProducerAdmission::unadmitted(),
            &mut charge,
        );
        (result(answer.outcome()), answer.usage().work_units)
    };
    (outcome, port.calls.get(), usage)
}

fn movement_case(alter: MoveAlter) -> (ResultKind, usize) {
    let (outcome, calls, _) = movement_case_with_limits(alter, ceilings());
    (outcome, calls)
}

#[derive(Clone, Copy)]
enum DeclAlter {
    None,
    PlacementIntent,
    PlacementToken,
    PlacementIssuance,
    PlacementSpend,
    PlacementDestination,
    Word,
    Version,
    Position,
    MissingOutput,
    MissingEntry,
    ExtraEntry,
    NonzeroNonce,
    DifferentContract,
    DifferentIssuing,
    DifferentCarrier,
    DifferentUnitAsset,
    MissingAmount,
}

fn declaration_case(at_issuance: bool, alter: DeclAlter) -> (ResultKind, usize, usize) {
    let context = Context(1);
    let funding = Funding(1);
    let spend = Spend(1);
    let issuance_intent = IssuanceIntent(1);
    let other_issuance_intent = IssuanceIntent(2);
    let other_spend = Spend(2);
    let candidate = Candidate(1);
    let basis = Basis(1);
    let condition = Condition(1);
    let output = Output(1);
    let payload = Payload(1);
    let locator = Locator(1);
    let evidence = Evidence(1);
    let affected = [&evidence];
    let request_limits = ceilings();
    let fee_asset = asset(2);
    let unit_asset = asset(3);
    let one = UnsignedMagnitude::from_bytes(&[1]);
    let two = UnsignedMagnitude::from_bytes(&[2]);
    let zero = UnsignedMagnitude::from_bytes(&[0]);
    let funding_inputs = [subject(2)];
    let funding_view = FundingView {
        association: Some(&funding),
        inputs: Some(if at_issuance { &[] } else { &funding_inputs }),
        fee_asset: Some(fee_asset),
        maximum_fee: Some(if at_issuance { one } else { zero }),
        change: Some(&[]),
    };
    let placement = if at_issuance {
        DeclarationPlacementView::AtIssuance {
            intent: Some(&issuance_intent),
            issuing: Some(subject(1)),
            contract_field: Some(&[5; 32]),
            destination: Some(&spend),
        }
    } else {
        DeclarationPlacementView::OnPath {
            asset: Some(unit_asset),
            issuance: Some(tx(4)),
            unit: Some(subject(1)),
            destination: Some(&spend),
        }
    };
    let view = SuppliedDeclarationView {
        context: Some(&context),
        word: Some([9; 32]),
        version: Some(FamilyVersion {
            major: 0,
            minor: 0,
            patch: 0,
        }),
        funding: Some(&funding_view),
        placement,
        limits: &request_limits,
    };
    let mut inputs = vec![InputCredit {
        subject: subject(1),
        role: if at_issuance {
            Role::Issuing
        } else {
            Role::Unit
        },
        native_position: 0,
        asset: if at_issuance { fee_asset } else { unit_asset },
        explicit_asset: true,
        explicit_value: true,
        amount: Some(if at_issuance { two } else { one }),
        spend_condition: &condition,
        binding: None,
        branch_evidence: None,
        availability_evidence: None,
    }];
    if !at_issuance {
        inputs.push(InputCredit {
            subject: subject(2),
            role: Role::Funding,
            native_position: 1,
            asset: unit_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            spend_condition: &condition,
            binding: None,
            branch_evidence: None,
            availability_evidence: None,
        });
    }
    let credits: Vec<_> = if at_issuance {
        vec![IssuanceCredit {
            issuing: subject(1),
            asset: unit_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            authorization: Some(&evidence),
        }]
    } else {
        vec![]
    };
    let mut outputs = vec![OutputDebit {
        position: 0,
        role: OutputRole::Unit {
            destination: &spend,
        },
        asset: if matches!(alter, DeclAlter::DifferentUnitAsset) {
            asset(4)
        } else {
            unit_asset
        },
        explicit_asset: true,
        explicit_value: true,
        amount: Some(one),
        output: &output,
    }];
    if !matches!(alter, DeclAlter::MissingOutput) {
        outputs.push(OutputDebit {
            position: 1,
            role: OutputRole::Declaration,
            asset: if at_issuance { fee_asset } else { unit_asset },
            explicit_asset: true,
            explicit_value: true,
            amount: if matches!(alter, DeclAlter::MissingAmount) {
                None
            } else {
                Some(one)
            },
            output: &output,
        });
    }
    if at_issuance {
        outputs.push(OutputDebit {
            position: 2,
            role: OutputRole::Fee,
            asset: fee_asset,
            explicit_asset: true,
            explicit_value: true,
            amount: Some(one),
            output: &output,
        });
    }
    let mut entries = vec![DeclarationEntry {
        word: if matches!(alter, DeclAlter::Word) {
            [8; 32]
        } else {
            [9; 32]
        },
        version: FamilyVersion {
            major: if matches!(alter, DeclAlter::Version) {
                1
            } else {
                0
            },
            minor: 0,
            patch: 0,
        },
        output_position: if matches!(alter, DeclAlter::Position) {
            7
        } else {
            1
        },
        payload: &payload,
        affected_paths: &affected,
    }];
    if matches!(alter, DeclAlter::MissingEntry) {
        entries.clear();
    }
    if matches!(alter, DeclAlter::ExtraEntry) {
        entries.push(DeclarationEntry {
            word: [9; 32],
            version: FamilyVersion {
                major: 0,
                minor: 0,
                patch: 0,
            },
            output_position: 1,
            payload: &payload,
            affected_paths: &affected,
        });
    }
    let body = ReportBody {
        operation: ReportOperation::Declaration,
        context: &context,
        funding: &funding,
        placement: if at_issuance {
            ReportedPlacement::AtIssuance(if matches!(alter, DeclAlter::PlacementIntent) {
                &other_issuance_intent
            } else {
                &issuance_intent
            })
        } else {
            ReportedPlacement::OnPath {
                token: if matches!(alter, DeclAlter::PlacementToken) {
                    asset(4)
                } else {
                    unit_asset
                },
                issuance: if matches!(alter, DeclAlter::PlacementIssuance) {
                    tx(5)
                } else {
                    tx(4)
                },
                spend: if matches!(alter, DeclAlter::PlacementSpend) {
                    subject(5)
                } else {
                    subject(1)
                },
                destination: if matches!(alter, DeclAlter::PlacementDestination) {
                    &other_spend
                } else {
                    &spend
                },
            }
        },
        candidate: &candidate,
        basis: &basis,
        inputs: &inputs,
        issuance_credits: &credits,
        outputs: &outputs,
        declarations: DeclarationSection { entries: &entries },
        obligations: &[],
    };
    let carrier = if at_issuance {
        DeclarationCarrier::AtIssuance(IssuanceSection {
            ordinary_input: true,
            issuing: if matches!(alter, DeclAlter::DifferentIssuing) {
                subject(5)
            } else {
                subject(1)
            },
            contract: if matches!(alter, DeclAlter::DifferentContract) {
                [4; 32]
            } else {
                [5; 32]
            },
            nonce: if matches!(alter, DeclAlter::NonzeroNonce) {
                [1; 32]
            } else {
                [0; 32]
            },
            explicit_asset: true,
            explicit_value: true,
            issued_amount: Some(one),
            null_reissuance_token: true,
            locator: &locator,
            claimed_asset: unit_asset,
            unit_position: 0,
        })
    } else {
        DeclarationCarrier::OnPath(MovementSection {
            asset: unit_asset,
            issuance: if matches!(alter, DeclAlter::DifferentCarrier) {
                tx(5)
            } else {
                tx(4)
            },
            consumed: subject(1),
            successor_position: 0,
            path_evidence: Some(&evidence),
        })
    };
    let mut port = FixturePort {
        issuance: None,
        movement: None,
        declaration: Some(DeclarationReport { body, carrier }),
        calls: Cell::new(0),
        need: None,
    };
    let mut charge = ConstructionCharge::new(ceilings());
    let (outcome, obligations) = {
        let answer = check_declaration_component(
            &view,
            &candidate,
            &basis,
            &mut port,
            ProducerAdmission::unadmitted(),
            &mut charge,
        );
        let outcome = result(answer.outcome());
        let obligations = match answer.outcome() {
            ConstructionComponentOutcome::ComponentChecked(checked) => {
                if !at_issuance {
                    assert!(checked.obligations().any(|row| row.kind
                        == super::super::values::NativeObligationKind::Continuation
                        && row.subject.is_some()));
                }
                checked.obligations().count()
            }
            _ => 0,
        };
        (outcome, obligations)
    };
    (outcome, port.calls.get(), obligations)
}

/// ´test:unit:charge´
#[test]
fn charge() {
    let normal = CALL_BOUND.with(Cell::get).unwrap();
    let normal_equality = EQUALITY_BOUND.with(Cell::get);
    EQUALITY_CALLS.with(|count| count.set(0));

    CALL_BOUND.with(|bound| bound.set(None));
    assert_eq!(
        issue_case(IssueAlter::None).0,
        ResultKind::Need(ConstructionComponentNeed::UnavailableChargeBound(
            ReportSubject::ProducerCall
        ))
    );
    assert_eq!(issue_case(IssueAlter::None).1, 0);
    CALL_BOUND.with(|bound| {
        bound.set(Some(ConstructionCallCharge {
            work_units: 200_000,
            ..normal
        }))
    });
    assert_eq!(
        issue_case(IssueAlter::None).0,
        ResultKind::Need(ConstructionComponentNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(issue_case(IssueAlter::None).1, 0);
    CALL_BOUND.with(|bound| {
        bound.set(Some(ConstructionCallCharge {
            work_units: usize::MAX,
            ..normal
        }))
    });
    assert_eq!(
        issue_case(IssueAlter::None).0,
        ResultKind::Need(ConstructionComponentNeed::UnrepresentableCharge(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(issue_case(IssueAlter::None).1, 0);
    CALL_BOUND.with(|bound| bound.set(Some(normal)));

    EQUALITY_CALLS.with(|count| count.set(0));
    EQUALITY_BOUND.with(|bound| bound.set(None));
    assert_eq!(
        issue_case(IssueAlter::None).0,
        ResultKind::Need(ConstructionComponentNeed::UnavailableChargeBound(
            ReportSubject::Context
        ))
    );
    assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);
    EQUALITY_BOUND.with(|bound| bound.set(Some(200_000)));
    assert_eq!(
        issue_case(IssueAlter::None).0,
        ResultKind::Need(ConstructionComponentNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);
    EQUALITY_BOUND.with(|bound| bound.set(normal_equality));

    let report_entry_limit = issue_case(IssueAlter::MissingProduction).2;
    let mut limits = ceilings();
    limits.work_units = report_entry_limit;
    let mut account = ConstructionCharge::new(limits);
    EQUALITY_CALLS.with(|count| count.set(0));
    let result = issue_case_with_charge(IssueAlter::None, &mut account);
    assert_eq!(
        result.0,
        ResultKind::Need(ConstructionComponentNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(result.1, 1);
    assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);

    let single = issue_case(IssueAlter::None).2;
    let mut limits = ceilings();
    limits.work_units = single.checked_mul(2).unwrap() + 1;
    let mut account = ConstructionCharge::new(limits);
    assert_eq!(
        issue_case_with_charge(IssueAlter::None, &mut account).0,
        ResultKind::Checked
    );
    let first = account.usage();
    assert_eq!(first.temporary_bytes, 0);
    assert_eq!(first.resident_bytes, 0);
    assert!(first.temporary_high_water > 0);
    assert!(first.resident_high_water > 0);
    assert_eq!(
        issue_case_with_charge(IssueAlter::None, &mut account).0,
        ResultKind::Checked
    );
    assert!(account.usage().work_units > first.work_units);
    assert_eq!(account.usage().temporary_bytes, 0);
    assert_eq!(account.usage().resident_bytes, 0);
    assert_eq!(
        issue_case_with_charge(IssueAlter::None, &mut account).0,
        ResultKind::Need(ConstructionComponentNeed::Intake(
            RequestIntakeNeed::AllowanceSpent(
                Dimension::WorkUnits,
                ChargeFault::ExhaustedDimension(Dimension::WorkUnits)
            )
        ))
    );

    let mut baseline = ConstructionCharge::new(ceilings());
    assert_eq!(
        issue_case_with_charge(IssueAlter::None, &mut baseline).0,
        ResultKind::Checked
    );
    let baseline_usage = baseline.usage();
    let mut reserved = ConstructionCharge::new(ceilings());
    reserved.reserve_temp(64).unwrap();
    reserved.reserve_resident(96).unwrap();
    assert_eq!(
        issue_case_with_charge(IssueAlter::None, &mut reserved).0,
        ResultKind::Checked
    );
    let retained = reserved.usage();
    assert_eq!(retained.temporary_bytes, 64);
    assert_eq!(retained.resident_bytes, 96);
    assert!(retained.temporary_high_water >= baseline_usage.temporary_high_water + 64);
    assert!(retained.resident_high_water >= baseline_usage.resident_high_water + 96);
}

/// ´test:unit:grounds´
#[test]
#[should_panic(expected = "assertion failed")]
fn grounds() {
    let _ = issue_case(IssueAlter::WrongGrounds);
}
