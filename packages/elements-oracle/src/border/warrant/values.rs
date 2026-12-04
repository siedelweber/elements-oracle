//! Borrowed account and subject values without admission (´schema:lwvalues:views´).

use core::marker::PhantomData;
use elements_witness_types::BlockHash;

pub trait WarrantNativeTypes: Sized {
    type SourceIdentity;
    type NativeRulesIdentity;
    type RecipeIdentity;
    type ProgramIdentity;
    type ConfigurationIdentity;
    type Constants;
    type RuleDomain;
    type Form;
    type ConstructorBounds;
    type Interpretation;
    type Place;
    type EvidenceIdentity;
    type Opening;
    type EvidenceSubject;
    type VerificationRule;
    type AssumptionSubject;
    type PolicyAdmission;
    type VerifierAdmission;

    fn source_equality_work_bound() -> Option<usize>;
    fn same_source(left: &Self::SourceIdentity, right: &Self::SourceIdentity) -> bool;
    fn native_rules_equality_work_bound() -> Option<usize>;
    fn same_native_rules(
        left: &Self::NativeRulesIdentity,
        right: &Self::NativeRulesIdentity,
    ) -> bool;
    fn recipe_equality_work_bound() -> Option<usize>;
    fn same_recipe(left: &Self::RecipeIdentity, right: &Self::RecipeIdentity) -> bool;
    fn program_equality_work_bound() -> Option<usize>;
    fn same_program(left: &Self::ProgramIdentity, right: &Self::ProgramIdentity) -> bool;
    fn configuration_equality_work_bound() -> Option<usize>;
    fn same_configuration(
        left: &Self::ConfigurationIdentity,
        right: &Self::ConfigurationIdentity,
    ) -> bool;
    fn constants_equality_work_bound() -> Option<usize>;
    fn same_constants(left: &Self::Constants, right: &Self::Constants) -> bool;
    fn rule_domain_equality_work_bound() -> Option<usize>;
    fn same_rule_domain(left: &Self::RuleDomain, right: &Self::RuleDomain) -> bool;
    fn form_equality_work_bound() -> Option<usize>;
    fn same_form(left: &Self::Form, right: &Self::Form) -> bool;
    fn constructor_bounds_equality_work_bound() -> Option<usize>;
    fn same_constructor_bounds(
        left: &Self::ConstructorBounds,
        right: &Self::ConstructorBounds,
    ) -> bool;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Premise {
    Qualification,
    Spending,
    Extension,
    Ancestry,
    Records,
    Deposit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimStatus {
    Assumed,
    Supported,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceKind {
    PaperArgument,
    SourceInspection,
    RecipeVector,
    NativeObservation,
}

pub enum Applicability<'a, N: WarrantNativeTypes> {
    SelectedBranch { good: BlockHash },
    ConfiguredRule { domain: &'a N::RuleDomain },
}

pub struct RealizationIdentity<'a, N: WarrantNativeTypes> {
    pub source: &'a N::SourceIdentity,
    pub native_rules: &'a N::NativeRulesIdentity,
    pub recipe: &'a N::RecipeIdentity,
    pub program: &'a N::ProgramIdentity,
}

pub struct CovenantSubject<'a, N: WarrantNativeTypes> {
    pub genesis: BlockHash,
    pub configuration: &'a N::ConfigurationIdentity,
    pub constants: &'a N::Constants,
    pub applicability: Applicability<'a, N>,
}

pub struct CoverageRow<'a, N: WarrantNativeTypes> {
    pub form: &'a N::Form,
    pub active_native_rules: &'a N::NativeRulesIdentity,
    pub constructor_bounds: &'a N::ConstructorBounds,
}

pub struct EnvelopeCoverage<'a, N: WarrantNativeTypes> {
    pub rows: &'a [CoverageRow<'a, N>],
}

pub struct EvidenceItem<'a, N: WarrantNativeTypes> {
    pub kind: EvidenceKind,
    pub identity: &'a N::EvidenceIdentity,
    pub opening: Option<&'a N::Opening>,
    pub subject: &'a N::EvidenceSubject,
    pub verification_rule: &'a N::VerificationRule,
    pub coverage: EnvelopeCoverage<'a, N>,
}

pub struct ClaimBasis<'a, N: WarrantNativeTypes> {
    pub premise: Premise,
    pub status: ClaimStatus,
    pub assumptions: &'a [N::AssumptionSubject],
    pub evidence: &'a [EvidenceItem<'a, N>],
}

pub struct RealizationAccount<'a, N: WarrantNativeTypes> {
    pub identity: RealizationIdentity<'a, N>,
    pub subject: CovenantSubject<'a, N>,
    pub claims: &'a [ClaimBasis<'a, N>],
    pub coverage: EnvelopeCoverage<'a, N>,
}

pub struct RelianceSubject<'a, N: WarrantNativeTypes> {
    pub expected: RealizationIdentity<'a, N>,
    pub subject: CovenantSubject<'a, N>,
    pub interpretation: &'a N::Interpretation,
    pub place: &'a N::Place,
    pub required_premises: &'a [Premise],
    pub required_coverage: EnvelopeCoverage<'a, N>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PremisePolicy<'a, A> {
    marker: PhantomData<&'a A>,
}

impl<'a, A> PremisePolicy<'a, A> {
    pub const fn unadmitted() -> Self {
        Self {
            marker: PhantomData,
        }
    }

    pub const fn is_admitted(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VerifierAssociation<'a, A> {
    marker: PhantomData<&'a A>,
}

impl<'a, A> VerifierAssociation<'a, A> {
    pub const fn unadmitted() -> Self {
        Self {
            marker: PhantomData,
        }
    }

    pub const fn is_admitted(&self) -> bool {
        false
    }
}

pub struct WarrantRequest<'a, N: WarrantNativeTypes> {
    pub account: &'a RealizationAccount<'a, N>,
    pub subject: &'a RelianceSubject<'a, N>,
    pub policy: &'a PremisePolicy<'a, N::PolicyAdmission>,
    pub verifier_association: &'a VerifierAssociation<'a, N::VerifierAdmission>,
}

pub struct VerifiedCoverageRow<'a, N: WarrantNativeTypes> {
    pub premise: Premise,
    pub row: CoverageRow<'a, N>,
}

pub struct VerificationReport<'a, N: WarrantNativeTypes> {
    pub item_identity: &'a N::EvidenceIdentity,
    pub verification_rule: &'a N::VerificationRule,
    pub requested: &'a RelianceSubject<'a, N>,
    pub opened: &'a N::Opening,
    pub covered: &'a [VerifiedCoverageRow<'a, N>],
    pub remaining_assumptions: &'a [N::AssumptionSubject],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VerifierCallCharge {
    pub input_bytes: usize,
    pub work_units: usize,
    pub temporary_bytes: usize,
    pub resident_bytes: usize,
    pub output_bytes: usize,
}

pub trait RealizationVerifier: WarrantNativeTypes {
    fn call_charge() -> Option<VerifierCallCharge>;

    fn open<'a>(
        &'a mut self,
        item: &'a EvidenceItem<'a, Self>,
        requested: &'a RelianceSubject<'a, Self>,
    ) -> Option<VerificationReport<'a, Self>>;
}
