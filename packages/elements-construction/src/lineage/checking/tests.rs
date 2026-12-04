use core::cell::Cell;

use super::*;
use crate::amounts::UnsignedMagnitude;
use crate::lineage::{
    ChangeDestination, LineageIssuanceCredit, LineageOutputDebit, SurplusDestination,
    check_lineage_warrant,
};
use elements_oracle::border::{
    ClaimBasis, CovenantSubject, CoverageRow, EnvelopeCoverage, Premise, PremisePolicy,
    RealizationAccount, RealizationIdentity, RealizationVerifier, RelianceSubject,
    VerificationReport, VerifierAssociation, VerifierCallCharge, WarrantNativeTypes, WarrantNeed,
    WarrantRequest,
};

struct Role<const F: u8, const R: u8>(u8);
#[expect(dead_code)] // Carried roles are deliberately opaque (´arg:lcvalues:bounds´).
struct Carry(u8);

thread_local! {
    static SOURCE_BOUND_AVAILABLE: Cell<bool> = const { Cell::new(true) };
    static PRODUCER_BOUND_AVAILABLE: Cell<bool> = const { Cell::new(true) };
    static CONTEXT_CALLS: Cell<usize> = const { Cell::new(0) };
    static SPEND_CALLS: Cell<usize> = const { Cell::new(0) };
    static SOURCE_CALLS: Cell<usize> = const { Cell::new(0) };
}

fn same<const F: u8, const R: u8>(a: &Role<F, R>, b: &Role<F, R>) -> bool {
    a.0 == b.0
}
fn leak<T>(value: T) -> &'static mut T {
    Box::leak(Box::new(value))
}
fn role<const F: u8, const R: u8>(n: u8) -> &'static Role<F, R> {
    leak(Role(n))
}
fn asset(n: u8) -> NativeAsset {
    NativeAsset::from_bytes([n; 32])
}
fn hash(n: u8) -> BlockHash {
    BlockHash::from_bytes([n; 32])
}
fn mag(bytes: &'static [u8]) -> UnsignedMagnitude<'static> {
    UnsignedMagnitude::from_bytes(bytes)
}
fn limits() -> elements_oracle::border::LocalCeilings {
    elements_oracle::border::LocalCeilings {
        input_bytes: 1_000_000,
        work_units: 1_000_000,
        temporary_bytes: 1_000_000,
        resident_bytes: 1_000_000,
        output_bytes: 1_000_000,
    }
}
fn child_limits() -> elements_oracle::border::LocalCeilings {
    elements_oracle::border::LocalCeilings {
        input_bytes: 10_000,
        work_units: 10_000,
        temporary_bytes: 10_000,
        resident_bytes: 10_000,
        output_bytes: 10_000,
    }
}

struct Adapter<const F: u8, const B: bool> {
    report: Option<&'static LineageReport<'static, Self>>,
    report_need: Option<LineageNeed>,
    calls: Cell<usize>,
    verifier_calls: Cell<usize>,
}

impl<const F: u8, const B: bool> WarrantNativeTypes for Adapter<F, B> {
    type SourceIdentity = Role<F, 0>;
    type NativeRulesIdentity = Role<F, 1>;
    type RecipeIdentity = Role<F, 2>;
    type ProgramIdentity = Role<F, 3>;
    type ConfigurationIdentity = Role<F, 4>;
    type Constants = Role<F, 5>;
    type RuleDomain = Role<F, 6>;
    type Form = Role<F, 7>;
    type ConstructorBounds = Role<F, 8>;
    type Interpretation = Carry;
    type Place = Carry;
    type EvidenceIdentity = Carry;
    type Opening = Carry;
    type EvidenceSubject = Carry;
    type VerificationRule = Carry;
    type AssumptionSubject = Carry;
    type PolicyAdmission = Carry;
    type VerifierAdmission = Carry;
    fn source_equality_work_bound() -> Option<usize> {
        SOURCE_BOUND_AVAILABLE.with(|available| available.get().then_some(1))
    }
    fn same_source(a: &Self::SourceIdentity, b: &Self::SourceIdentity) -> bool {
        SOURCE_CALLS.with(|calls| calls.set(calls.get() + 1));
        same(a, b)
    }
    fn native_rules_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_native_rules(a: &Self::NativeRulesIdentity, b: &Self::NativeRulesIdentity) -> bool {
        same(a, b)
    }
    fn recipe_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_recipe(a: &Self::RecipeIdentity, b: &Self::RecipeIdentity) -> bool {
        same(a, b)
    }
    fn program_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_program(a: &Self::ProgramIdentity, b: &Self::ProgramIdentity) -> bool {
        same(a, b)
    }
    fn configuration_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_configuration(
        a: &Self::ConfigurationIdentity,
        b: &Self::ConfigurationIdentity,
    ) -> bool {
        same(a, b)
    }
    fn constants_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_constants(a: &Self::Constants, b: &Self::Constants) -> bool {
        same(a, b)
    }
    fn rule_domain_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_rule_domain(a: &Self::RuleDomain, b: &Self::RuleDomain) -> bool {
        same(a, b)
    }
    fn form_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_form(a: &Self::Form, b: &Self::Form) -> bool {
        same(a, b)
    }
    fn constructor_bounds_equality_work_bound() -> Option<usize> {
        Some(1)
    }
    fn same_constructor_bounds(a: &Self::ConstructorBounds, b: &Self::ConstructorBounds) -> bool {
        same(a, b)
    }
}

impl<const F: u8, const B: bool> LineageNativeTypes for Adapter<F, B> {
    type Context = Role<F, 20>;
    type Placement = Role<F, 21>;
    type Funding = Role<F, 22>;
    type Input = Role<F, 23>;
    type Destination = Role<F, 24>;
    type Script = Carry;
    type Output = Carry;
    type PublicWitness = Carry;
    type Candidate = Role<F, 25>;
    type Basis = Role<F, 26>;
    type BranchEvidence = Role<F, 27>;
    type Availability = Role<F, 28>;
    type BirthSubject = Role<F, 29>;
    type SpendIntent = Role<F, 30>;
    type Binding = Role<F, 31>;
    type IssuanceSubject = Role<F, 32>;
    type ProducerAdmission = Carry;
    fn context_equality_bound() -> Option<usize> {
        B.then_some(1)
    }
    fn same_context(a: &Self::Context, b: &Self::Context) -> bool {
        CONTEXT_CALLS.with(|calls| calls.set(calls.get() + 1));
        same(a, b)
    }
    fn placement_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_placement(a: &Self::Placement, b: &Self::Placement) -> bool {
        same(a, b)
    }
    fn funding_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_funding(a: &Self::Funding, b: &Self::Funding) -> bool {
        same(a, b)
    }
    fn input_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_input(a: &Self::Input, b: &Self::Input) -> bool {
        same(a, b)
    }
    fn destination_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_destination(a: &Self::Destination, b: &Self::Destination) -> bool {
        same(a, b)
    }
    fn candidate_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_candidate(a: &Self::Candidate, b: &Self::Candidate) -> bool {
        same(a, b)
    }
    fn basis_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_basis(a: &Self::Basis, b: &Self::Basis) -> bool {
        same(a, b)
    }
    fn branch_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_branch(a: &Self::BranchEvidence, b: &Self::BranchEvidence) -> bool {
        same(a, b)
    }
    fn availability_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_availability(a: &Self::Availability, b: &Self::Availability) -> bool {
        same(a, b)
    }
    fn birth_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_birth(a: &Self::BirthSubject, b: &Self::BirthSubject) -> bool {
        same(a, b)
    }
    fn spend_intent_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_spend_intent(a: &Self::SpendIntent, b: &Self::SpendIntent) -> bool {
        SPEND_CALLS.with(|calls| calls.set(calls.get() + 1));
        same(a, b)
    }
    fn binding_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_binding(a: &Self::Binding, b: &Self::Binding) -> bool {
        same(a, b)
    }
    fn issuance_subject_equality_bound() -> Option<usize> {
        Some(1)
    }
    fn same_issuance_subject(a: &Self::IssuanceSubject, b: &Self::IssuanceSubject) -> bool {
        same(a, b)
    }
}

impl<const F: u8, const B: bool> RealizationVerifier for Adapter<F, B> {
    fn call_charge() -> Option<VerifierCallCharge> {
        panic!("verifier call charge is unavailable")
    }
    fn open<'r>(
        &'r mut self,
        _: &'r elements_oracle::border::EvidenceItem<'r, Self>,
        _: &'r RelianceSubject<'r, Self>,
    ) -> Option<VerificationReport<'r, Self>> {
        self.verifier_calls.set(self.verifier_calls.get() + 1);
        None
    }
}

impl<const F: u8, const B: bool> LineageProducerPort for Adapter<F, B> {
    fn producer_call_charge() -> Option<crate::accounting::ConstructionCallCharge> {
        PRODUCER_BOUND_AVAILABLE.with(|available| {
            available
                .get()
                .then_some(crate::accounting::ConstructionCallCharge {
                    input_bytes: 0,
                    work_units: 1,
                    temporary_bytes: 0,
                    resident_bytes: 0,
                    output_bytes: 0,
                })
        })
    }
    fn report<'r>(
        &'r mut self,
        _: &ValidatedLineageIntent<'_, '_, Self>,
    ) -> Result<&'r LineageReport<'r, Self>, LineageNeed> {
        self.calls.set(self.calls.get() + 1);
        if let Some(reason) = self.report_need {
            return Err(reason);
        }
        self.report
            .ok_or(LineageNeed::Capability(LineageRole::Producer))
    }
}

struct Fixture<const F: u8, const B: bool> {
    view: &'static mut SuppliedLineageView<'static, Adapter<F, B>>,
    report: &'static mut LineageReport<'static, Adapter<F, B>>,
    request: &'static WarrantRequest<'static, Adapter<F, B>>,
}

fn fixture<const F: u8, const B: bool>() -> Fixture<F, B> {
    let source = role::<F, 0>(1);
    let rules = role::<F, 1>(2);
    let recipe = role::<F, 2>(3);
    let program = role::<F, 3>(4);
    let config = role::<F, 4>(5);
    let constants = role::<F, 5>(6);
    let empty_claims: &'static [ClaimBasis<'static, Adapter<F, B>>] = &[];
    let account = leak(RealizationAccount {
        identity: RealizationIdentity {
            source,
            native_rules: rules,
            recipe,
            program,
        },
        subject: CovenantSubject {
            genesis: hash(1),
            configuration: config,
            constants,
            applicability: Applicability::SelectedBranch { good: hash(2) },
        },
        claims: empty_claims,
        coverage: EnvelopeCoverage { rows: &[] },
    });
    let reliance = leak(RelianceSubject {
        expected: RealizationIdentity {
            source,
            native_rules: rules,
            recipe,
            program,
        },
        subject: CovenantSubject {
            genesis: hash(1),
            configuration: config,
            constants,
            applicability: Applicability::SelectedBranch { good: hash(2) },
        },
        interpretation: leak(Carry(7)),
        place: leak(Carry(8)),
        required_premises: &[],
        required_coverage: EnvelopeCoverage { rows: &[] },
    });
    let policy = leak(PremisePolicy::<Carry>::unadmitted());
    let verifier = leak(VerifierAssociation::<Carry>::unadmitted());
    let request = leak(WarrantRequest {
        account,
        subject: &*reliance,
        policy,
        verifier_association: verifier,
    });
    let context = role::<F, 20>(10);
    let placement = role::<F, 21>(11);
    let funding = role::<F, 22>(12);
    let destination = role::<F, 24>(13);
    let candidate = role::<F, 25>(14);
    let basis = role::<F, 26>(15);
    let surrounding = role::<F, 30>(16);
    let output = leak(Carry(17));
    let funding_identity = role::<F, 23>(90);
    let funding_binding = role::<F, 31>(91);
    let funding_intent = leak([InputIntent {
        identity: funding_identity,
        role: InputRole::Funding,
        asset: asset(1),
        amount: mag(&[1]),
        spend_intent: surrounding,
        binding: Some(funding_binding),
    }]);
    let funding_credit = leak([LineageInputCredit {
        index: 100,
        identity: funding_identity,
        role: LineageInputRole::Funding,
        binding: Some(funding_binding),
        asset: asset(1),
        amount: mag(&[1]),
        spend_intent: surrounding,
        program: None,
        constants: None,
        birth: None,
        branch: None,
        availability: None,
        public_witness: None,
    }]);
    let debits = leak([LineageOutputDebit {
        position: 0,
        asset: asset(1),
        amount: mag(&[1]),
        role: LineageOutputRole::Successor {
            program,
            constants,
            destination,
            output,
        },
    }]);
    let report = leak(LineageReport {
        context,
        placement,
        funding,
        candidate,
        basis,
        surrounding_intent: surrounding,
        input_credits: funding_credit,
        issuance_credits: &[],
        output_debits: debits,
    });
    let view = leak(SuppliedLineageView {
        reliance: &*reliance,
        context: Some(context),
        genesis: hash(1),
        configuration: Some(config),
        applicability: Some(&reliance.subject.applicability),
        requested_constants: Some(constants),
        supplied_constants: Some(constants),
        placement: Some(placement),
        funding: Some(funding),
        candidate: Some(candidate),
        basis: Some(basis),
        operation: LineageOperation::Source,
        selected_asset: asset(1),
        requested_asset: asset(1),
        fixed_deposit: mag(&[1]),
        requested_deposit: mag(&[0, 1]),
        successor_destination: Some(destination),
        fee_asset: asset(1),
        maximum_fee: mag(&[]),
        inputs: funding_intent,
        change: &[],
        surplus: &[],
        surrounding_intent: Some(surrounding),
        surrounding_form: SurroundingForm::StandaloneHandle,
    });
    Fixture {
        view,
        report,
        request,
    }
}

fn adapter<const F: u8, const B: bool>(
    report: Option<&'static LineageReport<'static, Adapter<F, B>>>,
) -> Adapter<F, B> {
    Adapter {
        report,
        report_need: None,
        calls: Cell::new(0),
        verifier_calls: Cell::new(0),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Summary {
    Checked(WarrantOutcome),
    Refused(LineageRefused),
    Need(LineageNeed),
}

fn run<const F: u8, const B: bool>(f: Fixture<F, B>) -> (Summary, usize, LocalUsage) {
    let Fixture {
        view,
        report,
        request,
    } = f;
    let mut port = adapter::<F, B>(Some(report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(request, &mut port, child_limits(), &mut charge).unwrap();
    let (summary, usage) = {
        let answer = check_lineage_component(view, &warrant, &mut port, &mut charge);
        let summary = match answer.outcome() {
            LineageComponentOutcome::ComponentChecked(_) => Summary::Checked(warrant.outcome()),
            LineageComponentOutcome::ComponentRefused(reason) => Summary::Refused(*reason),
            LineageComponentOutcome::ComponentNeed(reason) => Summary::Need(*reason),
        };
        (summary, answer.usage())
    };
    (summary, port.calls.get(), usage)
}

fn set_handles(f: &mut Fixture<1, true>, count: u8) {
    let program = f.view.reliance.expected.program;
    let constants = f.view.supplied_constants.unwrap();
    let destination = f.view.successor_destination.unwrap();
    let spend = f.view.surrounding_intent.unwrap();
    let mut intents = Vec::new();
    let mut credits = Vec::new();
    for index in 0..count {
        let identity = role::<1, 23>(index + 1);
        let birth = role::<1, 29>(index + 1);
        let branch = role::<1, 27>(index + 1);
        let availability = role::<1, 28>(index + 1);
        intents.push(InputIntent {
            identity,
            role: InputRole::Handle {
                program,
                constants,
                birth,
                branch,
                availability,
            },
            asset: asset(1),
            amount: mag(&[1]),
            spend_intent: spend,
            binding: None,
        });
        credits.push(LineageInputCredit {
            index: u64::from(index),
            identity,
            role: LineageInputRole::Handle,
            binding: None,
            asset: asset(1),
            amount: mag(&[1]),
            spend_intent: spend,
            program: Some(program),
            constants: Some(constants),
            birth: Some(birth),
            branch: Some(branch),
            availability: Some(availability),
            public_witness: Some(leak(Carry(index))),
        });
    }
    intents.extend(f.view.inputs.iter().map(|input| InputIntent {
        identity: input.identity,
        role: InputRole::Funding,
        asset: input.asset,
        amount: input.amount,
        spend_intent: input.spend_intent,
        binding: input.binding,
    }));
    credits.extend(f.report.input_credits.iter().map(copy_input));
    f.view.inputs = Box::leak(intents.into_boxed_slice());
    f.report.input_credits = Box::leak(credits.into_boxed_slice());
    let mut outputs = vec![LineageOutputDebit {
        position: 0,
        asset: asset(1),
        amount: mag(&[1]),
        role: LineageOutputRole::Successor {
            program,
            constants,
            destination,
            output: leak(Carry(20)),
        },
    }];
    if count > 0 {
        f.view.change = leak([ChangeDestination {
            asset: asset(1),
            destination,
        }]);
        outputs.push(LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: UnsignedMagnitude::from_bytes(leak([count])),
            role: LineageOutputRole::Change {
                destination,
                output: leak(Carry(21)),
            },
        });
    }
    f.report.output_debits = Box::leak(outputs.into_boxed_slice());
}

fn copy_input<'a, N: LineageNativeTypes>(
    row: &LineageInputCredit<'a, N>,
) -> LineageInputCredit<'a, N> {
    LineageInputCredit {
        index: row.index,
        identity: row.identity,
        role: row.role,
        binding: row.binding,
        asset: row.asset,
        amount: row.amount,
        spend_intent: row.spend_intent,
        program: row.program,
        constants: row.constants,
        birth: row.birth,
        branch: row.branch,
        availability: row.availability,
        public_witness: row.public_witness,
    }
}

fn set_base_amount(
    f: &mut Fixture<1, true>,
    amount: UnsignedMagnitude<'static>,
    asset: NativeAsset,
) {
    let intent = &f.view.inputs[0];
    f.view.inputs = leak([InputIntent {
        identity: intent.identity,
        role: InputRole::Funding,
        asset,
        amount,
        spend_intent: intent.spend_intent,
        binding: intent.binding,
    }]);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.asset = asset;
    row.amount = amount;
    f.report.input_credits = leak([row]);
}

fn successor(
    f: &Fixture<1, true>,
    position: u64,
    asset_value: NativeAsset,
    amount: UnsignedMagnitude<'static>,
    destination: &'static Role<1, 24>,
) -> LineageOutputDebit<'static, Adapter<1, true>> {
    LineageOutputDebit {
        position,
        asset: asset_value,
        amount,
        role: LineageOutputRole::Successor {
            program: f.view.reliance.expected.program,
            constants: f.view.supplied_constants.unwrap(),
            destination,
            output: leak(Carry(20)),
        },
    }
}

fn altered_account(
    f: &Fixture<1, true>,
    claims: &'static [ClaimBasis<'static, Adapter<1, true>>],
    source: &'static Role<1, 0>,
) -> &'static RealizationAccount<'static, Adapter<1, true>> {
    let old = f.request.account;
    let applicability = match &old.subject.applicability {
        Applicability::SelectedBranch { good } => Applicability::SelectedBranch { good: *good },
        Applicability::ConfiguredRule { domain } => {
            Applicability::ConfiguredRule { domain: *domain }
        }
    };
    leak(RealizationAccount {
        identity: RealizationIdentity {
            source,
            native_rules: old.identity.native_rules,
            recipe: old.identity.recipe,
            program: old.identity.program,
        },
        subject: CovenantSubject {
            genesis: old.subject.genesis,
            configuration: old.subject.configuration,
            constants: old.subject.constants,
            applicability,
        },
        claims,
        coverage: EnvelopeCoverage {
            rows: old.coverage.rows,
        },
    })
}

fn request_with_account(
    f: &mut Fixture<1, true>,
    account: &'static RealizationAccount<'static, Adapter<1, true>>,
) {
    f.request = leak(WarrantRequest {
        account,
        subject: f.request.subject,
        policy: f.request.policy,
        verifier_association: f.request.verifier_association,
    });
}

fn request_with_required_claim(f: &mut Fixture<1, true>) {
    let old = f.request.subject;
    let applicability = match &old.subject.applicability {
        Applicability::SelectedBranch { good } => Applicability::SelectedBranch { good: *good },
        Applicability::ConfiguredRule { domain } => {
            Applicability::ConfiguredRule { domain: *domain }
        }
    };
    let reliance = leak(RelianceSubject {
        expected: RealizationIdentity {
            source: old.expected.source,
            native_rules: old.expected.native_rules,
            recipe: old.expected.recipe,
            program: old.expected.program,
        },
        subject: CovenantSubject {
            genesis: old.subject.genesis,
            configuration: old.subject.configuration,
            constants: old.subject.constants,
            applicability,
        },
        interpretation: old.interpretation,
        place: old.place,
        required_premises: leak([Premise::Qualification]),
        required_coverage: EnvelopeCoverage {
            rows: old.required_coverage.rows,
        },
    });
    f.view.reliance = reliance;
    f.view.applicability = Some(&reliance.subject.applicability);
    f.request = leak(WarrantRequest {
        account: f.request.account,
        subject: reliance,
        policy: f.request.policy,
        verifier_association: f.request.verifier_association,
    });
}

fn request_with_required_coverage(f: &mut Fixture<1, true>) {
    let old = f.request.subject;
    let applicability = match &old.subject.applicability {
        Applicability::SelectedBranch { good } => Applicability::SelectedBranch { good: *good },
        Applicability::ConfiguredRule { domain } => {
            Applicability::ConfiguredRule { domain: *domain }
        }
    };
    let rows = leak([CoverageRow {
        form: role::<1, 7>(99),
        active_native_rules: old.expected.native_rules,
        constructor_bounds: role::<1, 8>(99),
    }]);
    let reliance = leak(RelianceSubject {
        expected: RealizationIdentity {
            source: old.expected.source,
            native_rules: old.expected.native_rules,
            recipe: old.expected.recipe,
            program: old.expected.program,
        },
        subject: CovenantSubject {
            genesis: old.subject.genesis,
            configuration: old.subject.configuration,
            constants: old.subject.constants,
            applicability,
        },
        interpretation: old.interpretation,
        place: old.place,
        required_premises: old.required_premises,
        required_coverage: EnvelopeCoverage { rows },
    });
    f.view.reliance = reliance;
    f.view.applicability = Some(&reliance.subject.applicability);
    f.request = leak(WarrantRequest {
        account: f.request.account,
        subject: reliance,
        policy: f.request.policy,
        verifier_association: f.request.verifier_association,
    });
}

/// ´test:unit:lineage-shared-amounts´
#[test]
fn lineage_shared_amounts() {
    // (´verif:lccharge:reuse´)
    let mut charge = ConstructionCharge::new(limits());
    assert_eq!(
        amounts::amount_eq(mag(&[]), mag(&[0, 0]), &mut charge),
        Ok(true)
    );
    assert_eq!(
        amounts::amount_eq(mag(&[0, 1]), mag(&[1]), &mut charge),
        Ok(true)
    );
    let f = fixture::<1, true>();
    let mut charge = ConstructionCharge::new(limits());
    assert_eq!(amounts::check_balance(&*f.report, &mut charge), Ok(()));
    assert_eq!(
        amounts::fee_ordering(&*f.report, mag(&[]), &mut charge),
        Ok(Ordering::Equal)
    );
    let row = f.report.row_at(0);
    assert!(amounts::amount_belongs_to(row, asset(1)));
    assert!(!amounts::amount_belongs_to(row, asset(2)));
    #[cfg(debug_assertions)]
    {
        assert!(
            std::panic::catch_unwind(|| amounts::assert_amount_belongs_to(row, asset(2))).is_err()
        );
    }
    let f = fixture::<1, true>();
    f.report.input_credits = &[];
    f.report.issuance_credits = leak([
        LineageIssuanceCredit {
            subject: role::<1, 32>(18),
            asset: asset(1),
            amount: mag(&[255; 8]),
        },
        LineageIssuanceCredit {
            subject: role::<1, 32>(19),
            asset: asset(1),
            amount: mag(&[1]),
        },
    ]);
    f.report.output_debits = leak([successor(
        &f,
        0,
        asset(1),
        mag(&[1, 0, 0, 0, 0, 0, 0, 0, 0]),
        f.view.successor_destination.unwrap(),
    )]);
    assert_eq!(
        amounts::check_balance(&*f.report, &mut ConstructionCharge::new(limits())),
        Ok(())
    );
    let narrow = elements_oracle::border::LocalCeilings {
        work_units: 100,
        ..limits()
    };
    assert_eq!(
        amounts::check_balance(&*f.report, &mut ConstructionCharge::new(narrow)),
        Err(AmountFault::Charge(ChargeFault::ExhaustedDimension(
            Dimension::WorkUnits
        )))
    );
    let f = fixture::<1, true>();
    let first = successor(
        &f,
        0,
        asset(1),
        mag(&[1]),
        f.view.successor_destination.unwrap(),
    );
    f.report.output_debits = leak([
        first,
        LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[1]),
            role: LineageOutputRole::Fee,
        },
    ]);
    assert_eq!(
        amounts::fee_ordering(
            &*f.report,
            mag(&[0, 1]),
            &mut ConstructionCharge::new(limits())
        ),
        Ok(Ordering::Equal)
    );
    assert_eq!(
        amounts::fee_ordering(
            &*f.report,
            mag(&[0]),
            &mut ConstructionCharge::new(limits())
        ),
        Ok(Ordering::Greater)
    );
}

/// ´test:unit:lineage-native-roles´
#[test]
fn lineage_native_roles() {
    // (´verif:lcvalues:roles´)
    fn family<const F: u8>() {
        let f = fixture::<F, true>();
        let mut port = adapter::<F, true>(Some(&*f.report));
        let mut charge = ConstructionCharge::new(limits());
        let warrant =
            check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
        let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
        match answer.outcome() {
            LineageComponentOutcome::ComponentChecked(checked) => {
                assert!(!checked.is_admitted());
                assert!(ptr::eq(checked.report(), &*f.report));
                assert_eq!(
                    checked.warrant().outcome(),
                    WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
                );
            }
            _ => panic!("expected a conditional component"),
        }
        assert_eq!(port.verifier_calls.get(), 0);
    }
    family::<1>();
    family::<2>();
}

/// ´test:unit:lineage-warrant-reservation´
#[test]
fn lineage_warrant_reservation() {
    // (´verif:lccharge:warrant´)
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let small = elements_oracle::border::LocalCeilings {
        work_units: 1_000_000,
        ..child_limits()
    };
    SOURCE_CALLS.with(|calls| calls.set(0));
    assert!(matches!(
        check_lineage_warrant(f.request, &mut port, small, &mut charge),
        Err(LineageNeed::ExhaustedDimension(Dimension::WorkUnits))
    ));
    assert_eq!(SOURCE_CALLS.with(Cell::get), 0);
    let first = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    assert!(SOURCE_CALLS.with(Cell::get) > 0);
    assert_eq!(
        first.outcome(),
        WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
    );
    let used = charge.usage();
    let second = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    assert_eq!(second.outcome(), first.outcome());
    assert!(charge.usage().work_units > used.work_units);
    assert_eq!(charge.usage().resident_bytes, 0);
    for dimension in [
        Dimension::InputBytes,
        Dimension::WorkUnits,
        Dimension::TemporaryBytes,
        Dimension::ResidentBytes,
        Dimension::OutputBytes,
    ] {
        let mut parent = limits();
        match dimension {
            Dimension::InputBytes => parent.input_bytes = 0,
            Dimension::WorkUnits => parent.work_units = 0,
            Dimension::TemporaryBytes => parent.temporary_bytes = 0,
            Dimension::ResidentBytes => parent.resident_bytes = 0,
            Dimension::OutputBytes => parent.output_bytes = 0,
        }
        let mut charge = ConstructionCharge::new(parent);
        let result = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge);
        let expected = if dimension == Dimension::TemporaryBytes {
            LineageNeed::ExhaustedDimension(Dimension::TemporaryBytes)
        } else if dimension == Dimension::WorkUnits {
            LineageNeed::ExhaustedDimension(Dimension::WorkUnits)
        } else {
            LineageNeed::ExhaustedDimension(dimension)
        };
        assert!(matches!(result, Err(reason) if reason == expected));
    }
    let mut charge = ConstructionCharge::new(limits());
    charge.reserve_temp(17).unwrap();
    charge.reserve_resident(19).unwrap();
    charge.reserve_output(23).unwrap();
    let before = charge.usage();
    let _answer = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let after = charge.usage();
    assert_eq!(after.temporary_bytes, before.temporary_bytes);
    assert_eq!(after.resident_bytes, before.resident_bytes);
    assert_eq!(after.output_bytes, before.output_bytes);
    assert!(after.temporary_high_water >= before.temporary_high_water);
    assert!(after.resident_high_water >= before.resident_high_water);
    let mut charge = ConstructionCharge::new(limits());
    let reservation = charge.reserve_child(child_limits()).unwrap();
    let before = charge.usage();
    let impossible = LocalUsage {
        input_bytes: child_limits().input_bytes + 1,
        ..LocalUsage::default()
    };
    assert_eq!(
        charge.reconcile_child(reservation, impossible),
        Err(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))
    );
    assert_eq!(charge.usage(), before);
    charge.force_work(u64::MAX);
    assert_eq!(
        charge.reserve_work(1),
        Err(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))
    );
}

/// ´test:unit:lineage-intake´
#[test]
fn lineage_intake() {
    // (´verif:lccheck:intake´)
    assert_eq!(
        run(fixture::<1, true>()).0,
        Summary::Checked(WarrantOutcome::Need(WarrantNeed::PolicyAdmission))
    );
    let mut continuation = fixture::<1, true>();
    continuation.view.operation = LineageOperation::Continuation;
    set_handles(&mut continuation, 1);
    assert!(matches!(run(continuation).0, Summary::Checked(_)));
    let mut join = fixture::<1, true>();
    join.view.operation = LineageOperation::Join;
    set_handles(&mut join, 2);
    assert!(matches!(run(join).0, Summary::Checked(_)));
    let mut source_with_handle = fixture::<1, true>();
    set_handles(&mut source_with_handle, 1);
    assert_eq!(
        run(source_with_handle).0,
        Summary::Refused(LineageRefused::InvalidIntent(
            LineageIntentField::Cardinality
        ))
    );
    let f = fixture::<1, true>();
    f.view.context = None;
    assert_eq!(
        run(f).0,
        Summary::Need(LineageNeed::MissingOperand(LineageRole::Context))
    );
    let f = fixture::<1, true>();
    f.view.fixed_deposit = mag(&[0, 0]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(LineageIntentField::Deposit))
    );
    let f = fixture::<1, true>();
    f.view.requested_deposit = mag(&[2]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(LineageIntentField::Deposit))
    );
    let f = fixture::<1, true>();
    f.view.successor_destination = None;
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(
            LineageIntentField::Destination
        ))
    );
    for form in [
        SurroundingForm::AuthorTokenIssuance,
        SurroundingForm::AuthorTokenMovement,
        SurroundingForm::MarkerOrigin,
        SurroundingForm::MarkerAdvance,
        SurroundingForm::DeclarationAtIssuance,
        SurroundingForm::DeclarationOnPath,
        SurroundingForm::Other,
    ] {
        let f = fixture::<1, true>();
        f.view.surrounding_form = form;
        SPEND_CALLS.with(|calls| calls.set(0));
        let (result, calls, _) = run(f);
        assert_eq!(
            result,
            Summary::Need(LineageNeed::UnsupportedSurroundingForm(
                UnsupportedFormSubject::EnclosingOperation(form)
            ))
        );
        assert_eq!(calls, 0);
        assert_eq!(SPEND_CALLS.with(Cell::get), 0);
    }
    for role in [InputRole::Surrounding, InputRole::Issuing] {
        let f = fixture::<1, true>();
        let intent = &f.view.inputs[0];
        f.view.inputs = leak([InputIntent {
            identity: intent.identity,
            role,
            asset: intent.asset,
            amount: intent.amount,
            spend_intent: intent.spend_intent,
            binding: intent.binding,
        }]);
        let (result, calls, _) = run(f);
        assert_eq!(
            result,
            Summary::Refused(LineageRefused::InvalidIntent(
                LineageIntentField::InputRole(0)
            ))
        );
        assert_eq!(calls, 0);
    }
    let f = fixture::<1, true>();
    f.view.surrounding_form = SurroundingForm::Other;
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    charge.force_work(limits().work_units);
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    ));
    assert_eq!(port.calls.get(), 0);
    let f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(
            LineageIntentField::Cardinality
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Join;
    set_handles(&mut f, 1);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(
            LineageIntentField::Cardinality
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 2);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InvalidIntent(
            LineageIntentField::Cardinality
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let handle_identity = f.view.inputs[0].identity;
    let funding = &f.view.inputs[1];
    f.view.inputs = leak([
        InputIntent {
            identity: handle_identity,
            role: InputRole::Handle {
                program: f.view.reliance.expected.program,
                constants: f.view.supplied_constants.unwrap(),
                birth: role::<1, 29>(1),
                branch: role::<1, 27>(1),
                availability: role::<1, 28>(1),
            },
            asset: asset(1),
            amount: mag(&[1]),
            spend_intent: funding.spend_intent,
            binding: None,
        },
        InputIntent {
            identity: handle_identity,
            role: InputRole::Funding,
            asset: funding.asset,
            amount: funding.amount,
            spend_intent: funding.spend_intent,
            binding: funding.binding,
        },
    ]);
    let (result, calls, _) = run(f);
    assert_eq!(result, Summary::Refused(LineageRefused::DuplicateInput));
    assert_eq!(calls, 0);
    let f = fixture::<1, true>();
    let identity = role::<1, 23>(90);
    let spend = f.view.surrounding_intent.unwrap();
    let binding = role::<1, 31>(91);
    f.view.inputs = leak([
        InputIntent {
            identity,
            role: InputRole::Funding,
            asset: asset(1),
            amount: mag(&[1]),
            spend_intent: spend,
            binding: Some(binding),
        },
        InputIntent {
            identity,
            role: InputRole::Source,
            asset: asset(1),
            amount: mag(&[1]),
            spend_intent: spend,
            binding: Some(binding),
        },
    ]);
    let (result, calls, _) = run(f);
    assert_eq!(result, Summary::Refused(LineageRefused::DuplicateInput));
    assert_eq!(calls, 0);

    let f = fixture::<1, true>();
    f.view.selected_asset = asset(2);
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentRefused(LineageRefused::InvalidIntent(
            LineageIntentField::SelectedAsset
        ))
    ));
    assert_eq!(port.calls.get(), 0);
}

/// ´test:unit:lineage-report´
#[test]
fn lineage_report() {
    // (´verif:lccheck:report´)
    let mut f = fixture::<1, true>();
    f.view.maximum_fee = mag(&[0, 1]);
    set_base_amount(&mut f, mag(&[2]), asset(1));
    let first = successor(
        &f,
        0,
        asset(1),
        mag(&[1]),
        f.view.successor_destination.unwrap(),
    );
    f.report.output_debits = leak([
        first,
        LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[1]),
            role: LineageOutputRole::Fee,
        },
    ]);
    assert!(matches!(run(f).0, Summary::Checked(_)));
    for role in [LineageInputRole::Surrounding, LineageInputRole::Issuing] {
        let f = fixture::<1, true>();
        let mut row = copy_input(&f.report.input_credits[0]);
        row.role = role;
        f.report.input_credits = leak([row]);
        assert_eq!(
            run(f).0,
            Summary::Refused(LineageRefused::InconsistentReport(
                LineageReportField::Input(0)
            ))
        );
    }
    let f = fixture::<1, true>();
    let mut row = copy_input(&f.report.input_credits[0]);
    row.role = LineageInputRole::Handle;
    row.index = 104;
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let f = fixture::<1, true>();
    let supplied = &f.view.inputs[0];
    f.view.inputs = leak([InputIntent {
        identity: supplied.identity,
        role: InputRole::Source,
        asset: supplied.asset,
        amount: supplied.amount,
        spend_intent: supplied.spend_intent,
        binding: supplied.binding,
    }]);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.role = LineageInputRole::Handle;
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut first = copy_input(&f.report.input_credits[0]);
    first.role = LineageInputRole::Source;
    let funding = copy_input(&f.report.input_credits[1]);
    f.report.input_credits = leak([first, funding]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    port.report_need = Some(LineageNeed::UnsupportedSurroundingForm(
        UnsupportedFormSubject::PublicInput(104),
    ));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::UnsupportedSurroundingForm(
            UnsupportedFormSubject::PublicInput(104)
        ))
    ));
    assert_eq!(port.calls.get(), 1);
    let f = fixture::<1, true>();
    f.report.output_debits = leak([
        successor(
            &f,
            0,
            asset(1),
            mag(&[1]),
            f.view.successor_destination.unwrap(),
        ),
        LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[]),
            role: LineageOutputRole::Surrounding {
                intent: f.view.surrounding_intent.unwrap(),
                output: leak(Carry(22)),
            },
        },
    ]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Output(1)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Join;
    set_handles(&mut f, 2);
    let destination = f.view.successor_destination.unwrap();
    f.view.change = &[];
    f.view.surplus = leak([SurplusDestination {
        asset: asset(1),
        destination,
    }]);
    f.report.output_debits = leak([
        successor(&f, 0, asset(1), mag(&[1]), destination),
        LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[2]),
            role: LineageOutputRole::Surplus {
                destination,
                output: leak(Carry(22)),
            },
        },
    ]);
    assert!(matches!(run(f).0, Summary::Checked(_)));
    let mut f = fixture::<1, true>();
    set_base_amount(&mut f, mag(&[]), asset(1));
    assert_eq!(
        run(f).0,
        Summary::Need(LineageNeed::InsufficientFunds(asset(1)))
    );
    let mut f = fixture::<1, true>();
    set_base_amount(&mut f, mag(&[1]), asset(2));
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Balance(asset(2))
        ))
    );
    let mut f = fixture::<1, true>();
    set_base_amount(&mut f, mag(&[2]), asset(1));
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Balance(asset(1))
        ))
    );
    let f = fixture::<1, true>();
    let destination = f.view.successor_destination.unwrap();
    f.report.output_debits = leak([successor(&f, 1, asset(1), mag(&[1]), destination)]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Successor
        ))
    );
    let f = fixture::<1, true>();
    f.report.output_debits = leak([successor(
        &f,
        0,
        asset(1),
        mag(&[2]),
        f.view.successor_destination.unwrap(),
    )]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Successor
        ))
    );
    let f = fixture::<1, true>();
    f.report.output_debits = leak([successor(&f, 0, asset(1), mag(&[1]), role::<1, 24>(99))]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Successor
        ))
    );
    let f = fixture::<1, true>();
    let first = successor(
        &f,
        0,
        asset(1),
        mag(&[1]),
        f.view.successor_destination.unwrap(),
    );
    f.report.output_debits = leak([
        first,
        LineageOutputDebit {
            position: 0,
            asset: asset(1),
            amount: mag(&[0]),
            role: LineageOutputRole::Fee,
        },
    ]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Output(0)
        ))
    );
    let f = fixture::<1, true>();
    let first = successor(
        &f,
        0,
        asset(1),
        mag(&[1]),
        f.view.successor_destination.unwrap(),
    );
    f.report.output_debits = leak([
        first,
        LineageOutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[1]),
            role: LineageOutputRole::Fee,
        },
    ]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(LineageReportField::Fee))
    );
    let f = fixture::<1, true>();
    f.report.issuance_credits = leak([
        LineageIssuanceCredit {
            subject: role::<1, 32>(18),
            asset: asset(1),
            amount: mag(&[1]),
        },
        LineageIssuanceCredit {
            subject: role::<1, 32>(18),
            asset: asset(1),
            amount: mag(&[1]),
        },
    ]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Issuance(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    f.report.input_credits = &[];
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.birth = Some(role::<1, 29>(99));
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.branch = Some(role::<1, 27>(99));
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.asset = asset(2);
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Join;
    set_handles(&mut f, 2);
    let first = copy_input(&f.report.input_credits[0]);
    let mut second = copy_input(&f.report.input_credits[1]);
    second.index = first.index;
    f.report.input_credits = leak([first, second]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::InputIndex(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.binding = Some(role::<1, 31>(99));
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Binding(0)
        ))
    );
    let mut f = fixture::<1, true>();
    f.view.operation = LineageOperation::Continuation;
    set_handles(&mut f, 1);
    let mut row = copy_input(&f.report.input_credits[0]);
    row.role = LineageInputRole::Funding;
    f.report.input_credits = leak([row]);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::InconsistentReport(
            LineageReportField::Input(0)
        ))
    );
    let f = fixture::<1, true>();
    let identity = role::<1, 23>(90);
    let spend = f.view.surrounding_intent.unwrap();
    f.view.inputs = leak([InputIntent {
        identity,
        role: InputRole::Funding,
        asset: asset(1),
        amount: mag(&[]),
        spend_intent: spend,
        binding: Some(role::<1, 31>(91)),
    }]);
    f.report.input_credits = leak([LineageInputCredit {
        index: 0,
        identity,
        role: LineageInputRole::Funding,
        binding: None,
        asset: asset(1),
        amount: mag(&[]),
        spend_intent: spend,
        program: None,
        constants: None,
        birth: None,
        branch: None,
        availability: None,
        public_witness: None,
    }]);
    assert_eq!(
        run(f).0,
        Summary::Need(LineageNeed::MissingOperand(LineageRole::PrivateBinding))
    );

    let f = fixture::<1, true>();
    f.report.basis = role::<1, 26>(99);
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentRefused(LineageRefused::InconsistentReport(
            LineageReportField::Basis
        ))
    ));
}

/// ´test:unit:lineage-outcome-reasons´
#[test]
fn lineage_outcome_reasons() {
    // (´verif:lccheck:answers´)
    let mut f = fixture::<1, true>();
    let claims = leak([
        ClaimBasis {
            premise: Premise::Qualification,
            status: elements_oracle::border::ClaimStatus::Assumed,
            assumptions: &[],
            evidence: &[],
        },
        ClaimBasis {
            premise: Premise::Qualification,
            status: elements_oracle::border::ClaimStatus::Assumed,
            assumptions: &[],
            evidence: &[],
        },
    ]);
    let account = altered_account(&f, claims, f.request.account.identity.source);
    request_with_account(&mut f, account);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::WarrantRefused(
            WarrantRefused::DuplicateClaim(Premise::Qualification)
        ))
    );
    let mut f = fixture::<1, true>();
    let account = altered_account(&f, &[], role::<1, 0>(99));
    request_with_account(&mut f, account);
    assert_eq!(
        run(f).0,
        Summary::Refused(LineageRefused::WarrantRefused(
            WarrantRefused::ContradictorySubject(elements_oracle::border::SubjectField::Source)
        ))
    );
    let mut f = fixture::<1, true>();
    request_with_required_claim(&mut f);
    assert_eq!(
        run(f).0,
        Summary::Checked(WarrantOutcome::Need(WarrantNeed::MissingClaim(
            Premise::Qualification
        )))
    );
    let mut f = fixture::<1, true>();
    request_with_required_coverage(&mut f);
    assert_eq!(
        run(f).0,
        Summary::Checked(WarrantOutcome::Need(WarrantNeed::MissingCoverage(0)))
    );
    SOURCE_BOUND_AVAILABLE.with(|available| available.set(false));
    let f = fixture::<1, true>();
    assert_eq!(
        run(f).0,
        Summary::Checked(WarrantOutcome::Need(WarrantNeed::EqualityBound(
            elements_oracle::border::EqualityRole::Source
        )))
    );
    SOURCE_BOUND_AVAILABLE.with(|available| available.set(true));
    PRODUCER_BOUND_AVAILABLE.with(|available| available.set(false));
    let f = fixture::<1, true>();
    let (result, calls, _) = run(f);
    assert_eq!(
        result,
        Summary::Need(LineageNeed::UnavailableChargeBound(LineageRole::Producer))
    );
    assert_eq!(calls, 0);
    PRODUCER_BOUND_AVAILABLE.with(|available| available.set(true));
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(None);
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::Capability(LineageRole::Producer))
    ));
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let tiny = elements_oracle::border::LocalCeilings {
        work_units: 1,
        ..child_limits()
    };
    let warrant = check_lineage_warrant(f.request, &mut port, tiny, &mut charge).unwrap();
    assert!(matches!(
        warrant.outcome(),
        WarrantOutcome::AllowanceSpent { .. }
    ));
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::WarrantAllowance { .. })
    ));
    assert_eq!(port.calls.get(), 0);
    let f = fixture::<1, true>();
    let other = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*other.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentRefused(LineageRefused::InvalidIntent(
            LineageIntentField::Context
        ))
    ));
    assert_eq!(port.calls.get(), 0);
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    charge.force_work(u64::MAX);
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::UnrepresentableCharge(
            Dimension::WorkUnits
        ))
    ));
    assert_eq!(port.calls.get(), 0);
    let f = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    charge.force_work(limits().work_units);
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::ExhaustedDimension(
            Dimension::WorkUnits
        ))
    ));
    assert_eq!(port.calls.get(), 0);

    let f = fixture::<1, false>();
    CONTEXT_CALLS.with(|calls| calls.set(0));
    let mut port = adapter::<1, false>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(matches!(
        answer.outcome(),
        LineageComponentOutcome::ComponentNeed(LineageNeed::UnavailableChargeBound(
            LineageRole::Context
        ))
    ));
    assert_eq!(port.calls.get(), 1);
    assert_eq!(CONTEXT_CALLS.with(Cell::get), 0);
}

/// ´test:unit:lineage-answer-grounds´
#[test]
fn lineage_answer_grounds() {
    // (´verif:lccheck:grounds´)
    let f = fixture::<1, true>();
    let other = fixture::<1, true>();
    let mut port = adapter::<1, true>(Some(&*f.report));
    let mut charge = ConstructionCharge::new(limits());
    let warrant = check_lineage_warrant(f.request, &mut port, child_limits(), &mut charge).unwrap();
    let answer = check_lineage_component(&*f.view, &warrant, &mut port, &mut charge);
    assert!(same_answer_grounds(
        &answer,
        &*f.view,
        &warrant,
        Some(&*f.report)
    ));
    assert!(!same_answer_grounds(
        &answer,
        &*other.view,
        &warrant,
        Some(&*f.report)
    ));
    if let LineageComponentOutcome::ComponentChecked(checked) = answer.outcome() {
        assert!(same_component_grounds(
            checked, &*f.view, &warrant, &*f.report
        ));
        assert!(!same_component_grounds(
            checked,
            &*f.view,
            &warrant,
            &*other.report
        ));
    } else {
        panic!("expected a conditional component");
    }
    #[cfg(debug_assertions)]
    {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = make_checked_component(
                    &*f.view,
                    &*f.view,
                    &warrant,
                    &warrant,
                    &*f.report,
                    &*other.report,
                );
            }))
            .is_err()
        );
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = make_answer(
                    &*f.view,
                    &*other.view,
                    &warrant,
                    &warrant,
                    Some(&*f.report),
                    charge.usage(),
                    LineageComponentOutcome::ComponentNeed(LineageNeed::Capability(
                        LineageRole::Context,
                    )),
                );
            }))
            .is_err()
        );
    }
}
