//! Local qualification over supplied semantic fields (´def:wguide:scope´).

pub mod border;
pub mod predicates;
#[cfg_attr(not(test), expect(dead_code))]
// Private framing is used by the later producer (´def:fframe:scope´).
pub(crate) mod records;
pub mod state;
