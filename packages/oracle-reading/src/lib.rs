//! Synchronous reading over supplied values (´def:rguide:scope´).

mod amount;
mod comparison;
mod fold;
mod membership;
mod preparation;
mod storage;

pub use amount::AmountOwned;
pub use comparison::{FourChecks, Outcome, Reading, Verdict, read};
pub use fold::{
    Applied, FoldFault, FoldFaultKind, FoldRow, FoldState, FoldView, RefusedChange, TotalView,
};
pub use oracle_reading_types::*;
pub use preparation::{RefusedOperand, UnableNeed};
