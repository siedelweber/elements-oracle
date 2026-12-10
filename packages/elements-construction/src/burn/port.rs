//! Opaque producer roles and borrowed accounting report (´sig:bvalues:port´).

use core::marker::PhantomData;
use elements_oracle::border::FamilyVersion;
use elements_witness_types::{BurnTarget, NativeAsset};

use super::checking::ComponentNeed;
use super::values::{SuppliedBurnView, UnsignedMagnitude};

pub trait BurnNativeTypes: Sized {
    type Context;
    type Placement;
    type Funding;
    type Input;
    type InputRole;
    type Destination;
    type Script;
    type Output;
    type Payload;
    type Candidate;
    type Basis;
    type IssuanceSubject;
    type Admission;

    fn same_context(left: &Self::Context, right: &Self::Context) -> bool;
    fn same_placement(left: &Self::Placement, right: &Self::Placement) -> bool;
    fn same_funding(left: &Self::Funding, right: &Self::Funding) -> bool;
    fn same_input(left: &Self::Input, right: &Self::Input) -> bool;
    fn same_input_role(left: &Self::InputRole, right: &Self::InputRole) -> bool;
    fn same_destination(left: &Self::Destination, right: &Self::Destination) -> bool;
    fn same_candidate(left: &Self::Candidate, right: &Self::Candidate) -> bool;
    fn same_basis(left: &Self::Basis, right: &Self::Basis) -> bool;
    fn same_issuance_subject(left: &Self::IssuanceSubject, right: &Self::IssuanceSubject) -> bool;
}

pub struct InputCredit<'a, N: BurnNativeTypes> {
    pub identity: &'a N::Input,
    pub role: &'a N::InputRole,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
}

pub struct IssuanceCredit<'a, N: BurnNativeTypes> {
    pub subject: &'a N::IssuanceSubject,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
}

pub enum OutputRole<'a, N: BurnNativeTypes> {
    Burn {
        effect_index: usize,
        target: BurnTarget,
        version: FamilyVersion,
        output: &'a N::Output,
        payload: &'a N::Payload,
    },
    Fee,
    Change {
        destination: &'a N::Destination,
    },
    Other {
        output: &'a N::Output,
    },
}

pub struct OutputDebit<'a, N: BurnNativeTypes> {
    pub position: u64,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
    pub role: OutputRole<'a, N>,
}

pub struct BurnReport<'a, N: BurnNativeTypes> {
    pub context: &'a N::Context,
    pub placement: &'a N::Placement,
    pub funding: &'a N::Funding,
    pub candidate: &'a N::Candidate,
    pub basis: &'a N::Basis,
    pub input_credits: &'a [InputCredit<'a, N>],
    pub issuance_credits: &'a [IssuanceCredit<'a, N>],
    pub output_debits: &'a [OutputDebit<'a, N>],
}

pub trait BurnProducerPort: BurnNativeTypes {
    fn report<'r>(
        &'r mut self,
        view: &SuppliedBurnView<'_, Self>,
    ) -> Result<&'r BurnReport<'r, Self>, ComponentNeed>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortAdmission<'a, A> {
    marker: PhantomData<&'a A>,
}

impl<'a, A> PortAdmission<'a, A> {
    pub const fn unadmitted() -> Self {
        Self {
            marker: PhantomData,
        }
    }

    pub const fn is_admitted(&self) -> bool {
        false
    }
}
