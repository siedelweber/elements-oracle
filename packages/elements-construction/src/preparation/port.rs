//! Typed producer calls and conservative bounds (´sig:pcport:trait´).

use crate::intent::ValidatedRequestIntent;

use super::values::{
    ConstructionComponentNeed, ConstructionReportTypes, DeclarationReport, IssuanceReport,
    MovementReport,
};

pub trait ConstructionProducerPort: ConstructionReportTypes {
    fn report_issuance<'r>(
        &'r mut self,
        intent: &ValidatedRequestIntent<'_, Self>,
        candidate: &Self::Candidate,
        basis: &Self::Basis,
    ) -> Result<&'r IssuanceReport<'r, Self>, ConstructionComponentNeed>;

    fn report_movement<'r>(
        &'r mut self,
        intent: &ValidatedRequestIntent<'_, Self>,
        candidate: &Self::Candidate,
        basis: &Self::Basis,
    ) -> Result<&'r MovementReport<'r, Self>, ConstructionComponentNeed>;

    fn report_declaration<'r>(
        &'r mut self,
        intent: &ValidatedRequestIntent<'_, Self>,
        candidate: &Self::Candidate,
        basis: &Self::Basis,
    ) -> Result<&'r DeclarationReport<'r, Self>, ConstructionComponentNeed>;
}
