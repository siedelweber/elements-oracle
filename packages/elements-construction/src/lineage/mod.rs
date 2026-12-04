//! Supplied lineage intent and conditional report checking (´reg:lcguide:modules´).

mod checking;
mod port;
mod values;
mod warrant;

pub use crate::accounting::{ChargeFault, ConstructionCallCharge, ConstructionCharge};
pub use crate::amounts::UnsignedMagnitude;
pub use checking::{
    CheckedLineageComponent, LineageComponentAnswer, LineageComponentOutcome, LineageIntentField,
    LineageNeed, LineageRefused, LineageReportField, LineageRole, UnsupportedFormSubject,
    ValidatedLineageIntent, check_lineage_component,
};
pub use port::{
    LineageInputCredit, LineageInputRole, LineageIssuanceCredit, LineageOutputDebit,
    LineageOutputRole, LineageProducerAdmission, LineageProducerPort, LineageReport,
};
pub use values::{
    ChangeDestination, InputIntent, InputRole, LineageNativeTypes, LineageOperation,
    SuppliedLineageView, SurplusDestination, SurroundingForm,
};
pub use warrant::check_lineage_warrant;
