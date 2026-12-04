//! Borrowed lineage intent and native roles (´schema:lcvalues:view´).

use elements_oracle::border::{Applicability, RelianceSubject, WarrantNativeTypes};
use elements_witness_types::{BlockHash, NativeAsset};

use crate::amounts::UnsignedMagnitude;

pub trait LineageNativeTypes: WarrantNativeTypes {
    type Context;
    type Placement;
    type Funding;
    type Input;
    type Destination;
    type Script;
    type Output;
    type PublicWitness;
    type Candidate;
    type Basis;
    type BranchEvidence;
    type Availability;
    type BirthSubject;
    type SpendIntent;
    type Binding;
    type IssuanceSubject;
    type ProducerAdmission;

    fn context_equality_bound() -> Option<usize>;
    fn same_context(a: &Self::Context, b: &Self::Context) -> bool;
    fn placement_equality_bound() -> Option<usize>;
    fn same_placement(a: &Self::Placement, b: &Self::Placement) -> bool;
    fn funding_equality_bound() -> Option<usize>;
    fn same_funding(a: &Self::Funding, b: &Self::Funding) -> bool;
    fn input_equality_bound() -> Option<usize>;
    fn same_input(a: &Self::Input, b: &Self::Input) -> bool;
    fn destination_equality_bound() -> Option<usize>;
    fn same_destination(a: &Self::Destination, b: &Self::Destination) -> bool;
    fn candidate_equality_bound() -> Option<usize>;
    fn same_candidate(a: &Self::Candidate, b: &Self::Candidate) -> bool;
    fn basis_equality_bound() -> Option<usize>;
    fn same_basis(a: &Self::Basis, b: &Self::Basis) -> bool;
    fn branch_equality_bound() -> Option<usize>;
    fn same_branch(a: &Self::BranchEvidence, b: &Self::BranchEvidence) -> bool;
    fn availability_equality_bound() -> Option<usize>;
    fn same_availability(a: &Self::Availability, b: &Self::Availability) -> bool;
    fn birth_equality_bound() -> Option<usize>;
    fn same_birth(a: &Self::BirthSubject, b: &Self::BirthSubject) -> bool;
    fn spend_intent_equality_bound() -> Option<usize>;
    fn same_spend_intent(a: &Self::SpendIntent, b: &Self::SpendIntent) -> bool;
    fn binding_equality_bound() -> Option<usize>;
    fn same_binding(a: &Self::Binding, b: &Self::Binding) -> bool;
    fn issuance_subject_equality_bound() -> Option<usize>;
    fn same_issuance_subject(a: &Self::IssuanceSubject, b: &Self::IssuanceSubject) -> bool;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageOperation {
    Source,
    Continuation,
    Join,
}

/// Supplied enclosing operation form (´schema:lcvalues:view´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurroundingForm {
    StandaloneHandle,
    AuthorTokenIssuance,
    AuthorTokenMovement,
    MarkerOrigin,
    MarkerAdvance,
    DeclarationAtIssuance,
    DeclarationOnPath,
    Other,
}

pub enum InputRole<'a, N: LineageNativeTypes> {
    Handle {
        program: &'a N::ProgramIdentity,
        constants: &'a N::Constants,
        birth: &'a N::BirthSubject,
        branch: &'a N::BranchEvidence,
        availability: &'a N::Availability,
    },
    Source,
    Funding,
    Surrounding,
    Issuing,
}

pub struct InputIntent<'a, N: LineageNativeTypes> {
    pub identity: &'a N::Input,
    pub role: InputRole<'a, N>,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
    pub spend_intent: &'a N::SpendIntent,
    pub binding: Option<&'a N::Binding>,
}

pub struct ChangeDestination<'a, N: LineageNativeTypes> {
    pub asset: NativeAsset,
    pub destination: &'a N::Destination,
}

pub struct SurplusDestination<'a, N: LineageNativeTypes> {
    pub asset: NativeAsset,
    pub destination: &'a N::Destination,
}

pub struct SuppliedLineageView<'a, N: LineageNativeTypes> {
    pub reliance: &'a RelianceSubject<'a, N>,
    pub context: Option<&'a N::Context>,
    pub genesis: BlockHash,
    pub configuration: Option<&'a N::ConfigurationIdentity>,
    pub applicability: Option<&'a Applicability<'a, N>>,
    pub requested_constants: Option<&'a N::Constants>,
    pub supplied_constants: Option<&'a N::Constants>,
    pub placement: Option<&'a N::Placement>,
    pub funding: Option<&'a N::Funding>,
    pub candidate: Option<&'a N::Candidate>,
    pub basis: Option<&'a N::Basis>,
    pub operation: LineageOperation,
    pub selected_asset: NativeAsset,
    pub requested_asset: NativeAsset,
    pub fixed_deposit: UnsignedMagnitude<'a>,
    pub requested_deposit: UnsignedMagnitude<'a>,
    pub successor_destination: Option<&'a N::Destination>,
    pub fee_asset: NativeAsset,
    pub maximum_fee: UnsignedMagnitude<'a>,
    pub inputs: &'a [InputIntent<'a, N>],
    pub change: &'a [ChangeDestination<'a, N>],
    pub surplus: &'a [SurplusDestination<'a, N>],
    pub surrounding_intent: Option<&'a N::SpendIntent>,
    pub surrounding_form: SurroundingForm,
}
