//! Supplied burn intent and report consistency (´reg:bguide:modules´).

mod accounting;
mod checking;
mod port;
mod values;

pub use accounting::ConstructionCharge;
pub use checking::{
    CheckedBurnComponent, ComponentAnswer, ComponentNeed, ComponentOutcome, ComponentRefused,
    ReportRole, ValidatedBurnIntent, check_burn_component,
};
pub use port::{
    BurnNativeTypes, BurnProducerPort, BurnReport, InputCredit, IssuanceCredit, OutputDebit,
    OutputRole, PortAdmission, PortCallCharge,
};
pub use values::{BurnEffect, ChangeIntentView, InputIntent, SuppliedBurnView, UnsignedMagnitude};
