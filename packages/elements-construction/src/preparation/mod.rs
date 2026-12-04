//! Conditional construction component over a supplied report (´reg:pcguide:modules´).

mod checking;
mod port;
mod values;

pub use crate::accounting::{ChargeFault, ConstructionCallCharge, ConstructionCharge};
pub use crate::amounts::UnsignedMagnitude;
pub use checking::{
    check_declaration_component, check_issuance_component, check_movement_component,
};
pub use port::ConstructionProducerPort;
pub use values::{
    CarrierSubject, CheckedConstructionComponent, ConstructionComponentAnswer,
    ConstructionComponentNeed, ConstructionComponentOutcome, ConstructionComponentRefusal,
    ConstructionReportTypes, DeclarationCarrier, DeclarationEntry, DeclarationReport,
    DeclarationSection, InputCredit, IssuanceCredit, IssuanceReport, IssuanceSection,
    MovementReport, MovementSection, NativeObligation, NativeObligationKind, OutputDebit,
    OutputRole, ProducerAdmission, ReportBody, ReportOperation, ReportRef, ReportSubject,
    ReportedPlacement,
};
