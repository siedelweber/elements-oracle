//! Opaque roles, borrowed projections and a privately constructed answer (´def:scvalues:native´) (´sig:scvalues:call´).

use elements_witness_types::{BlockHash, NativeAsset};

use super::super::{Applicability, WarrantNativeTypes};

// Reuse warrant roles without changing its carried Interpretation role (´def:scvalues:native´).
pub trait SelectionNativeTypes: WarrantNativeTypes {
    type ReadingProfile;
    type RecordRecipe;
    type NamingRecipe;
    type PremiseClaims;
    type PremiseAccount;
    type PendingOrigin;
    type Claim;
    type Scope;

    fn same_interpretation(left: &Self::Interpretation, right: &Self::Interpretation) -> bool;
    fn same_reading_profile(left: &Self::ReadingProfile, right: &Self::ReadingProfile) -> bool;
    fn same_record_recipe(left: &Self::RecordRecipe, right: &Self::RecordRecipe) -> bool;
    fn same_naming_recipe(left: &Self::NamingRecipe, right: &Self::NamingRecipe) -> bool;
    fn same_premise_claims(left: &Self::PremiseClaims, right: &Self::PremiseClaims) -> bool;
    fn same_pending_origin(left: &Self::PendingOrigin, right: &Self::PendingOrigin) -> bool;
    fn same_scope(left: &Self::Scope, right: &Self::Scope) -> bool;
}

pub enum MarkerSelection<'a, N: SelectionNativeTypes> {
    Selected(NativeAsset),
    PendingOrigin(&'a N::PendingOrigin),
}

pub struct SelectionValues<'a, N: SelectionNativeTypes> {
    pub genesis: Option<BlockHash>,
    pub marker: Option<MarkerSelection<'a, N>>,
    pub burn: Option<NativeAsset>,
    pub configuration: Option<&'a N::ConfigurationIdentity>,
    pub interpretation: Option<&'a N::Interpretation>,
    pub constants: Option<&'a N::Constants>,
    pub premises: Option<&'a N::PremiseClaims>,
    pub reading_profile: Option<&'a N::ReadingProfile>,
    pub record_recipe: Option<&'a N::RecordRecipe>,
    pub naming_recipe: Option<&'a N::NamingRecipe>,
}

pub struct ClaimValues<'a, N: SelectionNativeTypes> {
    pub genesis: Option<BlockHash>,
    pub marker: Option<MarkerSelection<'a, N>>,
    pub burn: Option<NativeAsset>,
    pub configuration: Option<&'a N::ConfigurationIdentity>,
    pub interpretation: Option<&'a N::Interpretation>,
    pub constants: Option<&'a N::Constants>,
    pub premises: Option<&'a N::PremiseClaims>,
    pub reading_profile: Option<&'a N::ReadingProfile>,
}

pub enum ScopeAssociation<'a, N: SelectionNativeTypes> {
    Complete {
        scope: &'a N::Scope,
        values: &'a SelectionValues<'a, N>,
    },
    PendingOrigin {
        values: &'a SelectionValues<'a, N>,
    },
}

impl<'a, N: SelectionNativeTypes> ScopeAssociation<'a, N> {
    pub(super) fn values(&self) -> &'a SelectionValues<'a, N> {
        match self {
            Self::Complete { values, .. } | Self::PendingOrigin { values } => values,
        }
    }
}

pub enum SelectionChange<'a, N: SelectionNativeTypes> {
    Initial,
    Replacement {
        original: Option<&'a ScopeAssociation<'a, N>>,
    },
}

pub struct SelectionIntent<'a, N: SelectionNativeTypes> {
    pub values: &'a SelectionValues<'a, N>,
    pub change: SelectionChange<'a, N>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionSupportStatus {
    Supported,
    Unsupported(SelectionRole),
}

pub struct SelectionSupport<'a, N: SelectionNativeTypes> {
    pub interpretation: Option<&'a N::Interpretation>,
    pub status: SelectionSupportStatus,
}

pub enum SelectionClaim<'a, N: SelectionNativeTypes> {
    Complete(&'a N::Claim),
    PendingOrigin,
}

pub struct ClaimAssociation<'a, N: SelectionNativeTypes> {
    pub claim: Option<SelectionClaim<'a, N>>,
    pub applicability: Option<&'a Applicability<'a, N>>,
    pub premise_account: Option<&'a N::PremiseAccount>,
    pub values: &'a ClaimValues<'a, N>,
}

pub struct AvailableSelectionBasis<'a, N: SelectionNativeTypes> {
    pub support: Option<&'a SelectionSupport<'a, N>>,
    pub applicability: Option<&'a ClaimAssociation<'a, N>>,
    pub scope: Option<&'a ScopeAssociation<'a, N>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionLocation {
    Intent,
    Support,
    Applicability,
    Scope,
    Original,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionRole {
    Genesis,
    Marker,
    Burn,
    Configuration,
    Interpretation,
    Constants,
    Premises,
    ReadingProfile,
    RecordRecipe,
    NamingRecipe,
    Support,
    Claim,
    Applicability,
    PremiseAccount,
    Scope,
    Original,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionNeed {
    Missing(SelectionLocation, SelectionRole),
    Unsupported(SelectionRole),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionRefused {
    ConflictingSubject(SelectionLocation, SelectionRole),
    RebindingScope,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionOutcome {
    SelectionConsistent,
    PendingOrigin,
    Refused(SelectionRefused),
    Need(SelectionNeed),
}

pub struct SelectionCheck<'r, 'a, N: SelectionNativeTypes> {
    pub(super) intent: &'r SelectionIntent<'a, N>,
    pub(super) basis: &'r AvailableSelectionBasis<'a, N>,
    pub(super) outcome: SelectionOutcome,
}

impl<'r, 'a, N: SelectionNativeTypes> SelectionCheck<'r, 'a, N> {
    pub fn intent(&self) -> &'r SelectionIntent<'a, N> {
        self.intent
    }
    pub fn basis(&self) -> &'r AvailableSelectionBasis<'a, N> {
        self.basis
    }
    pub fn outcome(&self) -> SelectionOutcome {
        self.outcome
    }
}
