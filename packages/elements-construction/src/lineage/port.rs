//! Borrowed producer report without admission (´schema:lcvalues:report´).

use core::marker::PhantomData;
use elements_oracle::border::RealizationVerifier;
use elements_witness_types::NativeAsset;

use crate::accounting::ConstructionCallCharge;
use crate::amounts::UnsignedMagnitude;

use super::checking::{LineageNeed, ValidatedLineageIntent};
use super::values::LineageNativeTypes;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineageInputRole {
    Handle,
    Source,
    Funding,
    Surrounding,
    Issuing,
}

pub struct LineageInputCredit<'a, N: LineageNativeTypes> {
    pub index: u64,
    pub identity: &'a N::Input,
    pub role: LineageInputRole,
    pub binding: Option<&'a N::Binding>,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
    pub spend_intent: &'a N::SpendIntent,
    pub program: Option<&'a N::ProgramIdentity>,
    pub constants: Option<&'a N::Constants>,
    pub birth: Option<&'a N::BirthSubject>,
    pub branch: Option<&'a N::BranchEvidence>,
    pub availability: Option<&'a N::Availability>,
    pub public_witness: Option<&'a N::PublicWitness>,
}

pub struct LineageIssuanceCredit<'a, N: LineageNativeTypes> {
    pub subject: &'a N::IssuanceSubject,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
}

pub enum LineageOutputRole<'a, N: LineageNativeTypes> {
    Successor {
        program: &'a N::ProgramIdentity,
        constants: &'a N::Constants,
        destination: &'a N::Destination,
        output: &'a N::Output,
    },
    Change {
        destination: &'a N::Destination,
        output: &'a N::Output,
    },
    Surplus {
        destination: &'a N::Destination,
        output: &'a N::Output,
    },
    Fee,
    Surrounding {
        intent: &'a N::SpendIntent,
        output: &'a N::Output,
    },
}

pub struct LineageOutputDebit<'a, N: LineageNativeTypes> {
    pub position: u64,
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
    pub role: LineageOutputRole<'a, N>,
}

pub struct LineageReport<'a, N: LineageNativeTypes> {
    pub context: &'a N::Context,
    pub placement: &'a N::Placement,
    pub funding: &'a N::Funding,
    pub candidate: &'a N::Candidate,
    pub basis: &'a N::Basis,
    pub surrounding_intent: &'a N::SpendIntent,
    pub input_credits: &'a [LineageInputCredit<'a, N>],
    pub issuance_credits: &'a [LineageIssuanceCredit<'a, N>],
    pub output_debits: &'a [LineageOutputDebit<'a, N>],
}

pub trait LineageProducerPort: LineageNativeTypes + RealizationVerifier {
    fn producer_call_charge() -> Option<ConstructionCallCharge>;

    fn report<'r>(
        &'r mut self,
        view: &ValidatedLineageIntent<'_, '_, Self>,
    ) -> Result<&'r LineageReport<'r, Self>, LineageNeed>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LineageProducerAdmission<'a, A> {
    marker: PhantomData<&'a A>,
}

impl<'a, A> LineageProducerAdmission<'a, A> {
    pub const fn unadmitted() -> Self {
        Self {
            marker: PhantomData,
        }
    }

    pub const fn is_admitted(&self) -> bool {
        false
    }
}
