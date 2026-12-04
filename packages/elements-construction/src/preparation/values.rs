//! Borrowed construction reports and privately grounded answers (´schema:pcvalues:reports´) (´def:pcvalues:answer´).

use core::marker::PhantomData;
use elements_oracle::border::{Dimension, FamilyVersion, LocalUsage};
use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::amounts::UnsignedMagnitude;
use crate::intent::{
    ConstructionNativeTypes, RequestIntakeAnswer, RequestIntakeNeed, RequestIntakeRefusal,
    RequestView, Role, ValidatedRequestIntent,
};

// Only report comparisons impose bounds on native associations (´def:pcvalues:native´).
pub trait ConstructionReportTypes: ConstructionNativeTypes + Sized {
    type Candidate;
    type Basis;
    type Output;
    type Payload;
    type SpendCondition;
    type BindingAssociation;
    type EvidenceSubject;
    type LocatorAssociation;
    type Admission;

    fn context_equality_bound() -> Option<usize>;
    fn same_context(left: &Self::RequestedContext, right: &Self::RequestedContext) -> bool;
    fn funding_equality_bound() -> Option<usize>;
    fn same_funding(left: &Self::FundingAssociation, right: &Self::FundingAssociation) -> bool;
    fn spend_equality_bound() -> Option<usize>;
    fn same_spend(left: &Self::NativeSpendIntent, right: &Self::NativeSpendIntent) -> bool;
    fn issuance_equality_bound() -> Option<usize>;
    fn same_issuance(left: &Self::IssuanceIntent, right: &Self::IssuanceIntent) -> bool;
    fn candidate_equality_bound() -> Option<usize>;
    fn same_candidate(left: &Self::Candidate, right: &Self::Candidate) -> bool;
    fn basis_equality_bound() -> Option<usize>;
    fn same_basis(left: &Self::Basis, right: &Self::Basis) -> bool;
}

pub enum ReportedPlacement<'a, N: ConstructionReportTypes> {
    OutsideLineage,
    AtIssuance(&'a N::IssuanceIntent),
    OnPath {
        token: NativeAsset,
        issuance: TransactionId,
        spend: OutputSubject,
        destination: &'a N::NativeSpendIntent,
    },
    Intersection,
}

pub struct InputCredit<'a, N: ConstructionReportTypes> {
    pub subject: OutputSubject,
    pub role: Role,
    pub native_position: u64,
    pub asset: NativeAsset,
    pub explicit_asset: bool,
    pub explicit_value: bool,
    pub amount: Option<UnsignedMagnitude<'a>>,
    pub spend_condition: &'a N::SpendCondition,
    pub binding: Option<&'a N::BindingAssociation>,
    pub branch_evidence: Option<&'a N::EvidenceSubject>,
    pub availability_evidence: Option<&'a N::EvidenceSubject>,
}

pub struct IssuanceCredit<'a, N: ConstructionReportTypes> {
    pub issuing: OutputSubject,
    pub asset: NativeAsset,
    pub explicit_asset: bool,
    pub explicit_value: bool,
    pub amount: Option<UnsignedMagnitude<'a>>,
    pub authorization: Option<&'a N::EvidenceSubject>,
}

pub enum OutputRole<'a, N: ConstructionReportTypes> {
    Unit {
        destination: &'a N::NativeSpendIntent,
    },
    Declaration,
    Fee,
    Change {
        destination: &'a N::NativeSpendIntent,
    },
    Surplus {
        destination: &'a N::NativeSpendIntent,
    },
    Handle,
}

pub struct OutputDebit<'a, N: ConstructionReportTypes> {
    pub position: u64,
    pub role: OutputRole<'a, N>,
    pub asset: NativeAsset,
    pub explicit_asset: bool,
    pub explicit_value: bool,
    pub amount: Option<UnsignedMagnitude<'a>>,
    pub output: &'a N::Output,
}

pub struct DeclarationEntry<'a, N: ConstructionReportTypes> {
    pub word: [u8; 32],
    pub version: FamilyVersion,
    pub output_position: u64,
    pub payload: &'a N::Payload,
    pub affected_paths: &'a [&'a N::EvidenceSubject],
}

pub struct DeclarationSection<'a, N: ConstructionReportTypes> {
    pub entries: &'a [DeclarationEntry<'a, N>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeObligationKind {
    ChainRules,
    InputProducer,
    Availability,
    Binding,
    Balance,
    Validity,
    Issuance,
    Locator,
    Isolation,
    Continuation,
    AffectedPaths,
    CanonicalOutput,
    Authorization,
}

pub struct NativeObligation<'a, N: ConstructionReportTypes> {
    pub kind: NativeObligationKind,
    pub subject: Option<&'a N::EvidenceSubject>,
}

pub struct ReportBody<'a, N: ConstructionReportTypes> {
    pub operation: ReportOperation,
    pub context: &'a N::RequestedContext,
    pub funding: &'a N::FundingAssociation,
    pub placement: ReportedPlacement<'a, N>,
    pub candidate: &'a N::Candidate,
    pub basis: &'a N::Basis,
    pub inputs: &'a [InputCredit<'a, N>],
    pub issuance_credits: &'a [IssuanceCredit<'a, N>],
    pub outputs: &'a [OutputDebit<'a, N>],
    pub declarations: DeclarationSection<'a, N>,
    pub obligations: &'a [NativeObligation<'a, N>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportOperation {
    Issuance,
    Movement,
    Declaration,
}

pub struct IssuanceSection<'a, N: ConstructionReportTypes> {
    pub ordinary_input: bool,
    pub issuing: OutputSubject,
    pub contract: [u8; 32],
    pub nonce: [u8; 32],
    pub explicit_asset: bool,
    pub explicit_value: bool,
    pub issued_amount: Option<UnsignedMagnitude<'a>>,
    pub null_reissuance_token: bool,
    pub locator: &'a N::LocatorAssociation,
    pub claimed_asset: NativeAsset,
    pub unit_position: u64,
}

pub struct MovementSection<'a, N: ConstructionReportTypes> {
    pub asset: NativeAsset,
    pub issuance: TransactionId,
    pub consumed: OutputSubject,
    pub successor_position: u64,
    pub path_evidence: Option<&'a N::EvidenceSubject>,
}

pub struct IssuanceReport<'a, N: ConstructionReportTypes> {
    pub body: ReportBody<'a, N>,
    pub carrier: IssuanceSection<'a, N>,
}

pub struct MovementReport<'a, N: ConstructionReportTypes> {
    pub body: ReportBody<'a, N>,
    pub carrier: MovementSection<'a, N>,
}

pub enum DeclarationCarrier<'a, N: ConstructionReportTypes> {
    AtIssuance(IssuanceSection<'a, N>),
    OnPath(MovementSection<'a, N>),
}

pub struct DeclarationReport<'a, N: ConstructionReportTypes> {
    pub body: ReportBody<'a, N>,
    pub carrier: DeclarationCarrier<'a, N>,
}

pub enum ReportRef<'r, N: ConstructionReportTypes> {
    Issuance(&'r IssuanceReport<'r, N>),
    Movement(&'r MovementReport<'r, N>),
    Declaration(&'r DeclarationReport<'r, N>),
}

impl<'r, N: ConstructionReportTypes> ReportRef<'r, N> {
    pub fn body(&self) -> &'r ReportBody<'r, N> {
        match self {
            Self::Issuance(report) => &report.body,
            Self::Movement(report) => &report.body,
            Self::Declaration(report) => &report.body,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportSubject {
    ProducerCall,
    Operation,
    Inputs,
    Outputs,
    Declarations,
    Credits,
    Context,
    Funding,
    Placement,
    Candidate,
    Basis,
    Input(usize),
    IssuanceCredit(usize),
    Output(u64),
    Declaration(usize),
    Issuance,
    Movement,
    Fee,
    Balance(NativeAsset),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CarrierSubject {
    Intersection,
    UnsupportedReportedEffect(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstructionComponentRefusal {
    Intake(RequestIntakeRefusal),
    InconsistentReport(ReportSubject),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstructionComponentNeed {
    Intake(RequestIntakeNeed),
    MissingProduction,
    MissingEvidence(ReportSubject),
    CarrierNotAdmitted(CarrierSubject),
    InsufficientFunds(NativeAsset),
    UnavailableChargeBound(ReportSubject),
    ExhaustedDimension(Dimension),
    UnrepresentableCharge(Dimension),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProducerAdmission<'a, A> {
    marker: PhantomData<&'a A>,
}

impl<'a, A> ProducerAdmission<'a, A> {
    pub const fn unadmitted() -> Self {
        Self {
            marker: PhantomData,
        }
    }

    pub const fn is_admitted(&self) -> bool {
        false
    }
}

pub struct CheckedConstructionComponent<'v, 'r, N: ConstructionReportTypes> {
    pub(super) intake: RequestIntakeAnswer<'v, N>,
    pub(super) report: ReportRef<'r, N>,
    pub(super) candidate: &'v N::Candidate,
    pub(super) basis: &'v N::Basis,
    pub(super) admission: ProducerAdmission<'v, N::Admission>,
}

impl<'v, 'r, N: ConstructionReportTypes> CheckedConstructionComponent<'v, 'r, N> {
    pub fn validated_intent(&self) -> &ValidatedRequestIntent<'v, N> {
        match self.intake.outcome() {
            crate::intent::RequestIntakeOutcome::IntentChecked(value) => value,
            _ => unreachable!("checked component has checked intake"),
        }
    }

    pub fn intake(&self) -> &RequestIntakeAnswer<'v, N> {
        &self.intake
    }

    pub fn report(&self) -> &ReportRef<'r, N> {
        &self.report
    }

    pub fn candidate(&self) -> &'v N::Candidate {
        self.candidate
    }

    pub fn basis(&self) -> &'v N::Basis {
        self.basis
    }

    pub fn admission(&self) -> &ProducerAdmission<'v, N::Admission> {
        &self.admission
    }

    pub fn obligations(&self) -> impl Iterator<Item = NativeObligation<'r, N>> + '_ {
        const COMMON: [NativeObligationKind; 6] = [
            NativeObligationKind::ChainRules,
            NativeObligationKind::InputProducer,
            NativeObligationKind::Availability,
            NativeObligationKind::Binding,
            NativeObligationKind::Balance,
            NativeObligationKind::Validity,
        ];
        let operation = match &self.report {
            ReportRef::Issuance(_) => &[
                NativeObligationKind::Issuance,
                NativeObligationKind::Locator,
                NativeObligationKind::Isolation,
            ][..],
            ReportRef::Movement(_) => &[
                NativeObligationKind::Continuation,
                NativeObligationKind::Isolation,
            ][..],
            ReportRef::Declaration(report) => match report.carrier {
                DeclarationCarrier::AtIssuance(_) => &[
                    NativeObligationKind::Issuance,
                    NativeObligationKind::Locator,
                    NativeObligationKind::Isolation,
                ][..],
                DeclarationCarrier::OnPath(_) => &[
                    NativeObligationKind::Continuation,
                    NativeObligationKind::Isolation,
                ][..],
            },
        };
        let requested_declaration = match self.intake.view() {
            RequestView::Declaration(_) => true,
            RequestView::Issuance(view) => view.common.declaration.is_some(),
            RequestView::Movement(view) => view.common.declaration.is_some(),
        };
        let body = self.report.body();
        let path_subject = match &self.report {
            ReportRef::Movement(report) => report.carrier.path_evidence,
            ReportRef::Declaration(report) => match &report.carrier {
                DeclarationCarrier::OnPath(carrier) => carrier.path_evidence,
                DeclarationCarrier::AtIssuance(_) => None,
            },
            ReportRef::Issuance(_) => None,
        };
        let fixed = COMMON
            .into_iter()
            .chain(operation.iter().copied())
            .chain(
                requested_declaration
                    .then_some([
                        NativeObligationKind::AffectedPaths,
                        NativeObligationKind::CanonicalOutput,
                    ])
                    .into_iter()
                    .flatten(),
            )
            .map(move |kind| NativeObligation {
                kind,
                subject: if kind == NativeObligationKind::Continuation {
                    path_subject.or_else(|| {
                        body.obligations
                            .iter()
                            .find(|row| row.kind == kind)
                            .and_then(|row| row.subject)
                    })
                } else {
                    body.obligations
                        .iter()
                        .find(|row| row.kind == kind)
                        .and_then(|row| row.subject)
                },
            });
        let inputs = body.inputs.iter().flat_map(|row| {
            [
                NativeObligation {
                    kind: NativeObligationKind::Availability,
                    subject: row.availability_evidence,
                },
                NativeObligation {
                    kind: NativeObligationKind::InputProducer,
                    subject: row.branch_evidence,
                },
            ]
        });
        let credits = body.issuance_credits.iter().map(|row| NativeObligation {
            kind: NativeObligationKind::Authorization,
            subject: row.authorization,
        });
        let paths = body.declarations.entries.iter().flat_map(|entry| {
            entry.affected_paths.iter().map(|subject| NativeObligation {
                kind: NativeObligationKind::AffectedPaths,
                subject: Some(*subject),
            })
        });
        let repeated = body
            .obligations
            .iter()
            .enumerate()
            .filter_map(move |(index, row)| {
                let applicable = COMMON.contains(&row.kind)
                    || operation.contains(&row.kind)
                    || requested_declaration
                        && matches!(
                            row.kind,
                            NativeObligationKind::AffectedPaths
                                | NativeObligationKind::CanonicalOutput
                        );
                let prior_same = body.obligations[..index]
                    .iter()
                    .any(|prior| prior.kind == row.kind);
                (applicable && prior_same).then_some(NativeObligation {
                    kind: row.kind,
                    subject: row.subject,
                })
            });
        fixed
            .chain(inputs)
            .chain(credits)
            .chain(paths)
            .chain(repeated)
    }
}

pub enum ConstructionComponentOutcome<'v, 'r, N: ConstructionReportTypes> {
    ComponentChecked(CheckedConstructionComponent<'v, 'r, N>),
    ComponentRefused(ConstructionComponentRefusal),
    ComponentNeed(ConstructionComponentNeed),
}

pub struct ConstructionComponentAnswer<'v, 'r, N: ConstructionReportTypes> {
    pub(super) view: RequestView<'v, N>,
    pub(super) usage: LocalUsage,
    pub(super) outcome: ConstructionComponentOutcome<'v, 'r, N>,
}

impl<'v, 'r, N: ConstructionReportTypes> ConstructionComponentAnswer<'v, 'r, N> {
    pub fn view(&self) -> &RequestView<'v, N> {
        &self.view
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    pub fn outcome(&self) -> &ConstructionComponentOutcome<'v, 'r, N> {
        &self.outcome
    }
}
