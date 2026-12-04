//! Borrowed request projections and private intake answers (´schema:rivalues:views´) (´sig:rivalues:calls´).

use elements_oracle::border::{Dimension, FamilyVersion, LocalCeilings, LocalUsage};
use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::accounting::ChargeFault;
use crate::amounts::UnsignedMagnitude;

pub trait ConstructionNativeTypes {
    type RequestedContext;
    type NativeSpendIntent;
    type FundingAssociation;
    type IssuanceIntent;
    type LineageIntent;
    type LineageConstants;
}

pub struct ChangeView<'a, N: ConstructionNativeTypes> {
    pub asset: Option<NativeAsset>,
    pub destination: Option<&'a N::NativeSpendIntent>,
}

pub struct FundingView<'a, N: ConstructionNativeTypes> {
    pub association: Option<&'a N::FundingAssociation>,
    pub inputs: Option<&'a [OutputSubject]>,
    pub fee_asset: Option<NativeAsset>,
    pub maximum_fee: Option<UnsignedMagnitude<'a>>,
    pub change: Option<&'a [ChangeView<'a, N>]>,
}

pub struct DeclarationIntentView {
    pub word: Option<[u8; 32]>,
    pub version: Option<FamilyVersion>,
}

pub struct IntersectionView<'a, N: ConstructionNativeTypes> {
    pub intent: Option<&'a N::LineageIntent>,
    pub constants: Option<&'a N::LineageConstants>,
    pub handles: Option<&'a [OutputSubject]>,
    pub sources: Option<&'a [OutputSubject]>,
    pub selected_asset: Option<NativeAsset>,
    pub requested_asset: Option<NativeAsset>,
    pub fixed_deposit: Option<UnsignedMagnitude<'a>>,
    pub requested_deposit: Option<UnsignedMagnitude<'a>>,
    pub surplus: Option<&'a [ChangeView<'a, N>]>,
}

pub enum PlacementView<'a, N: ConstructionNativeTypes> {
    OutsideLineage,
    Intersection(Option<&'a IntersectionView<'a, N>>),
}

pub struct CommonIntentView<'a, N: ConstructionNativeTypes> {
    pub context: Option<&'a N::RequestedContext>,
    pub destination: Option<&'a N::NativeSpendIntent>,
    pub funding: Option<&'a FundingView<'a, N>>,
    pub placement: Option<PlacementView<'a, N>>,
    pub declaration: Option<&'a DeclarationIntentView>,
    pub limits: &'a LocalCeilings,
}

pub struct SuppliedIssuanceView<'a, N: ConstructionNativeTypes> {
    pub common: CommonIntentView<'a, N>,
    pub issuing: Option<OutputSubject>,
    pub contract_field: Option<&'a [u8; 32]>,
}

pub struct SuppliedMovementView<'a, N: ConstructionNativeTypes> {
    pub common: CommonIntentView<'a, N>,
    pub asset: Option<NativeAsset>,
    pub issuance: Option<TransactionId>,
    pub unit: Option<OutputSubject>,
}

pub enum DeclarationPlacementView<'a, N: ConstructionNativeTypes> {
    AtIssuance {
        intent: Option<&'a N::IssuanceIntent>,
        issuing: Option<OutputSubject>,
        contract_field: Option<&'a [u8; 32]>,
        destination: Option<&'a N::NativeSpendIntent>,
    },
    OnPath {
        asset: Option<NativeAsset>,
        issuance: Option<TransactionId>,
        unit: Option<OutputSubject>,
        destination: Option<&'a N::NativeSpendIntent>,
    },
}

pub struct SuppliedDeclarationView<'a, N: ConstructionNativeTypes> {
    pub context: Option<&'a N::RequestedContext>,
    pub word: Option<[u8; 32]>,
    pub version: Option<FamilyVersion>,
    pub funding: Option<&'a FundingView<'a, N>>,
    pub placement: DeclarationPlacementView<'a, N>,
    pub limits: &'a LocalCeilings,
}

pub enum RequestView<'a, N: ConstructionNativeTypes> {
    Issuance(&'a SuppliedIssuanceView<'a, N>),
    Movement(&'a SuppliedMovementView<'a, N>),
    Declaration(&'a SuppliedDeclarationView<'a, N>),
}

impl<'a, N: ConstructionNativeTypes> RequestView<'a, N> {
    pub(crate) fn borrowed(&self) -> Self {
        match self {
            Self::Issuance(view) => Self::Issuance(view),
            Self::Movement(view) => Self::Movement(view),
            Self::Declaration(view) => Self::Declaration(view),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Issuing,
    Unit,
    Funding,
    Handle,
    Source,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoleOccurrence {
    pub role: Role,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Field {
    Context,
    Issuing,
    Unit,
    Destination,
    ContractField,
    Asset,
    Issuance,
    Funding,
    FundingInputs,
    FeeAsset,
    MaximumFee,
    Change,
    ChangeAsset(usize),
    ChangeDestination(usize),
    Placement,
    Intersection,
    DeclarationWord,
    DeclarationVersion,
    LineageIntent,
    LineageConstants,
    HandleInputs,
    SourceInputs,
    SelectedAsset,
    RequestedAsset,
    FixedDeposit,
    RequestedDeposit,
    Surplus,
    SurplusAsset(usize),
    SurplusDestination(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestIntakeRefusal {
    ConflictingInputs(RoleOccurrence, RoleOccurrence),
    BadVersion,
    InvalidIntent(Field),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestIntakeNeed {
    MissingOperand(Field),
    UnavailableChargeBound(Field),
    AllowanceSpent(Dimension, ChargeFault),
}

pub struct ValidatedRequestIntent<'a, N: ConstructionNativeTypes> {
    view: RequestView<'a, N>,
}

impl<'a, N: ConstructionNativeTypes> ValidatedRequestIntent<'a, N> {
    pub fn view(&self) -> &RequestView<'a, N> {
        &self.view
    }
}

pub enum RequestIntakeOutcome<'s, 'a, N: ConstructionNativeTypes> {
    IntentChecked(&'s ValidatedRequestIntent<'a, N>),
    Refused(&'s RequestIntakeRefusal),
    Need(&'s RequestIntakeNeed),
}

pub(crate) enum StoredOutcome<'a, N: ConstructionNativeTypes> {
    Checked(ValidatedRequestIntent<'a, N>),
    Refused(RequestIntakeRefusal),
    Need(RequestIntakeNeed),
}

pub struct RequestIntakeAnswer<'a, N: ConstructionNativeTypes> {
    view: RequestView<'a, N>,
    outcome: StoredOutcome<'a, N>,
    usage: LocalUsage,
}

impl<'a, N: ConstructionNativeTypes> RequestIntakeAnswer<'a, N> {
    pub(crate) fn new(
        view: RequestView<'a, N>,
        outcome: StoredOutcome<'a, N>,
        usage: LocalUsage,
    ) -> Self {
        Self {
            view,
            outcome,
            usage,
        }
    }

    pub fn view(&self) -> &RequestView<'a, N> {
        &self.view
    }

    pub fn outcome(&self) -> RequestIntakeOutcome<'_, 'a, N> {
        match &self.outcome {
            StoredOutcome::Checked(value) => RequestIntakeOutcome::IntentChecked(value),
            StoredOutcome::Refused(value) => RequestIntakeOutcome::Refused(value),
            StoredOutcome::Need(value) => RequestIntakeOutcome::Need(value),
        }
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }
}

impl<'a, N: ConstructionNativeTypes> ValidatedRequestIntent<'a, N> {
    pub(crate) fn new(view: RequestView<'a, N>) -> Self {
        Self { view }
    }
}
