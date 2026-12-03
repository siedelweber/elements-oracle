//! Synchronous reading over supplied values (´def:rguide:scope´).

mod amount;
mod budget;
mod comparison;
mod fold;
mod membership;
mod preparation;

pub use amount::AmountOwned;
pub use budget::{MembershipCeilings, MembershipUsage};
pub use comparison::{FourChecks, Outcome, Reading, Verdict, read};
pub use fold::{Applied, FoldFault, FoldFaultKind, FoldRow, FoldState, FoldView, RefusedChange};
pub use oracle_reading_types::*;
pub use preparation::{RefusedOperand, UnableNeed};
