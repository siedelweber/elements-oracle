//! Borrowed supplied selection consistency (´def:scguide:scope´).

mod checking;
mod values;

pub use checking::check_selection;
pub use values::{
    AvailableSelectionBasis, ClaimAssociation, ClaimValues, MarkerSelection, ScopeAssociation,
    SelectionChange, SelectionCheck, SelectionClaim, SelectionIntent, SelectionLocation,
    SelectionNativeTypes, SelectionNeed, SelectionOutcome, SelectionRefused, SelectionRole,
    SelectionSupport, SelectionSupportStatus, SelectionValues,
};
