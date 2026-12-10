//! Borrowed burn intent over opaque native roles (´schema:bvalues:view´).

use elements_oracle::border::FamilyVersion;
use elements_witness_types::{BurnTarget, NativeAsset};

use super::port::BurnNativeTypes;
pub use crate::amounts::UnsignedMagnitude;

pub struct BurnEffect<'a> {
    pub target: BurnTarget,
    pub amount: UnsignedMagnitude<'a>,
    pub version: FamilyVersion,
}

pub struct InputIntent<'a, N: BurnNativeTypes> {
    pub identity: &'a N::Input,
    pub role: &'a N::InputRole,
}

pub struct ChangeIntentView<'a, N: BurnNativeTypes> {
    pub asset: NativeAsset,
    pub destination: &'a N::Destination,
}

pub struct SuppliedBurnView<'a, N: BurnNativeTypes> {
    pub context: &'a N::Context,
    pub placement: Option<&'a N::Placement>,
    pub surrounding_placement: Option<&'a N::Placement>,
    pub funding: &'a N::Funding,
    pub candidate: &'a N::Candidate,
    pub basis: &'a N::Basis,
    pub selected_beta: NativeAsset,
    pub burn_asset: NativeAsset,
    pub effects: &'a [BurnEffect<'a>],
    pub inputs: &'a [InputIntent<'a, N>],
    pub change: &'a [ChangeIntentView<'a, N>],
    pub fee_asset: NativeAsset,
    pub maximum_fee: UnsignedMagnitude<'a>,
}
