use core::cell::Cell;
use core::ptr;
use elements_witness_types::BlockHash;

use super::*;
use crate::border::warrant::values::{
    ClaimBasis, ClaimStatus, CovenantSubject, EnvelopeCoverage, EvidenceItem, EvidenceKind,
    PremisePolicy, RealizationAccount, RealizationIdentity, RelianceSubject, VerificationReport,
    VerifiedCoverageRow, VerifierAssociation, VerifierCallCharge,
};

thread_local! {
    static EQUALITY_CALLS: Cell<usize> = const { Cell::new(0) };
    static VERIFIER_BOUND_CALLS: Cell<usize> = const { Cell::new(0) };
    static VERIFIER_OPEN_CALLS: Cell<usize> = const { Cell::new(0) };
}

struct Opaque<const F: u8, const R: u8>([u8; 8]);

impl<const F: u8, const R: u8> Opaque<F, R> {
    const fn new(byte: u8) -> Self {
        Self([byte; 8])
    }
}

#[expect(dead_code)] // Carried-only fixture values are deliberately never inspected (´arg:lwvalues:bounds´).
struct Carried<const F: u8, const R: u8>(u8);

fn same<const F: u8, const R: u8>(left: &Opaque<F, R>, right: &Opaque<F, R>) -> bool {
    EQUALITY_CALLS.with(|count| count.set(count.get() + 1));
    left.0 == right.0
}

struct Adapter<const F: u8, const SOURCE_BOUND: bool>;

impl<const F: u8, const SOURCE_BOUND: bool> WarrantNativeTypes for Adapter<F, SOURCE_BOUND> {
    type SourceIdentity = Opaque<F, 0>;
    type NativeRulesIdentity = Opaque<F, 1>;
    type RecipeIdentity = Opaque<F, 2>;
    type ProgramIdentity = Opaque<F, 3>;
    type ConfigurationIdentity = Opaque<F, 4>;
    type Constants = Opaque<F, 5>;
    type RuleDomain = Opaque<F, 6>;
    type Form = Opaque<F, 7>;
    type ConstructorBounds = Opaque<F, 8>;
    type Interpretation = Carried<F, 9>;
    type Place = Carried<F, 10>;
    type EvidenceIdentity = Carried<F, 11>;
    type Opening = Carried<F, 12>;
    type EvidenceSubject = Carried<F, 13>;
    type VerificationRule = Carried<F, 14>;
    type AssumptionSubject = Carried<F, 15>;
    type PolicyAdmission = Carried<F, 16>;
    type VerifierAdmission = Carried<F, 17>;

    fn source_equality_work_bound() -> Option<usize> {
        SOURCE_BOUND.then_some(8)
    }
    fn same_source(a: &Self::SourceIdentity, b: &Self::SourceIdentity) -> bool {
        same(a, b)
    }
    fn native_rules_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_native_rules(a: &Self::NativeRulesIdentity, b: &Self::NativeRulesIdentity) -> bool {
        same(a, b)
    }
    fn recipe_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_recipe(a: &Self::RecipeIdentity, b: &Self::RecipeIdentity) -> bool {
        same(a, b)
    }
    fn program_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_program(a: &Self::ProgramIdentity, b: &Self::ProgramIdentity) -> bool {
        same(a, b)
    }
    fn configuration_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_configuration(
        a: &Self::ConfigurationIdentity,
        b: &Self::ConfigurationIdentity,
    ) -> bool {
        same(a, b)
    }
    fn constants_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_constants(a: &Self::Constants, b: &Self::Constants) -> bool {
        same(a, b)
    }
    fn rule_domain_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_rule_domain(a: &Self::RuleDomain, b: &Self::RuleDomain) -> bool {
        same(a, b)
    }
    fn form_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_form(a: &Self::Form, b: &Self::Form) -> bool {
        same(a, b)
    }
    fn constructor_bounds_equality_work_bound() -> Option<usize> {
        Some(8)
    }
    fn same_constructor_bounds(a: &Self::ConstructorBounds, b: &Self::ConstructorBounds) -> bool {
        same(a, b)
    }
}

impl<const F: u8, const SOURCE_BOUND: bool> RealizationVerifier for Adapter<F, SOURCE_BOUND> {
    fn call_charge() -> Option<VerifierCallCharge> {
        VERIFIER_BOUND_CALLS.with(|count| count.set(count.get() + 1));
        Some(VerifierCallCharge::default())
    }

    fn open<'a>(
        &'a mut self,
        _: &'a EvidenceItem<'a, Self>,
        _: &'a RelianceSubject<'a, Self>,
    ) -> Option<VerificationReport<'a, Self>> {
        VERIFIER_OPEN_CALLS.with(|count| count.set(count.get() + 1));
        None
    }
}

fn leak<T>(value: T) -> &'static mut T {
    Box::leak(Box::new(value))
}
fn hash(byte: u8) -> BlockHash {
    BlockHash::from_bytes([byte; 32])
}
fn limits() -> LocalCeilings {
    LocalCeilings {
        input_bytes: 10_000,
        work_units: 10_000,
        temporary_bytes: 10_000,
        resident_bytes: 10_000,
        output_bytes: 10_000,
    }
}
fn clear_counts() {
    EQUALITY_CALLS.with(|count| count.set(0));
    VERIFIER_BOUND_CALLS.with(|count| count.set(0));
    VERIFIER_OPEN_CALLS.with(|count| count.set(0));
}
fn verifier_calls() -> (usize, usize) {
    (
        VERIFIER_BOUND_CALLS.with(Cell::get),
        VERIFIER_OPEN_CALLS.with(Cell::get),
    )
}

struct Fixture<const F: u8, const SOURCE_BOUND: bool> {
    request: &'static WarrantRequest<'static, Adapter<F, SOURCE_BOUND>>,
    account: &'static RealizationAccount<'static, Adapter<F, SOURCE_BOUND>>,
    reliance: &'static RelianceSubject<'static, Adapter<F, SOURCE_BOUND>>,
    report: &'static VerificationReport<'static, Adapter<F, SOURCE_BOUND>>,
    policy: &'static PremisePolicy<'static, Carried<F, 16>>,
    verifier: &'static VerifierAssociation<'static, Carried<F, 17>>,
    other_source: &'static Opaque<F, 0>,
    other_native_rules: &'static Opaque<F, 1>,
    other_recipe: &'static Opaque<F, 2>,
    other_program: &'static Opaque<F, 3>,
    other_configuration: &'static Opaque<F, 4>,
    other_constants: &'static Opaque<F, 5>,
    domain: &'static Opaque<F, 6>,
    other_domain: &'static Opaque<F, 6>,
    other_form: &'static Opaque<F, 7>,
    opening: &'static Carried<F, 12>,
}

fn fixture<const F: u8, const SOURCE_BOUND: bool>() -> Fixture<F, SOURCE_BOUND> {
    let source = leak(Opaque::<F, 0>::new(1));
    let native_rules = leak(Opaque::<F, 1>::new(2));
    let recipe = leak(Opaque::<F, 2>::new(3));
    let program = leak(Opaque::<F, 3>::new(4));
    let configuration = leak(Opaque::<F, 4>::new(5));
    let constants = leak(Opaque::<F, 5>::new(6));
    let domain = leak(Opaque::<F, 6>::new(7));
    let other_domain = leak(Opaque::<F, 6>::new(8));
    let form = leak(Opaque::<F, 7>::new(9));
    let other_form = leak(Opaque::<F, 7>::new(10));
    let bounds = leak(Opaque::<F, 8>::new(11));
    let interpretation = leak(Carried::<F, 9>(12));
    let place = leak(Carried::<F, 10>(13));
    let evidence_identity = leak(Carried::<F, 11>(14));
    let opening = leak(Carried::<F, 12>(15));
    let evidence_subject = leak(Carried::<F, 13>(16));
    let rule = leak(Carried::<F, 14>(17));
    let assumptions = leak([Carried::<F, 15>(18)]);
    let coverage_rows = leak([CoverageRow {
        form: &*form,
        active_native_rules: &*native_rules,
        constructor_bounds: &*bounds,
    }]);
    let evidence = leak([EvidenceItem {
        kind: EvidenceKind::NativeObservation,
        identity: &*evidence_identity,
        opening: None,
        subject: &*evidence_subject,
        verification_rule: &*rule,
        coverage: EnvelopeCoverage {
            rows: coverage_rows,
        },
    }]);
    let claims = leak([ClaimBasis {
        premise: Premise::Qualification,
        status: ClaimStatus::Assumed,
        assumptions,
        evidence,
    }]);
    let account = leak(RealizationAccount {
        identity: RealizationIdentity {
            source: &*source,
            native_rules: &*native_rules,
            recipe: &*recipe,
            program: &*program,
        },
        subject: CovenantSubject {
            genesis: hash(1),
            configuration: &*configuration,
            constants: &*constants,
            applicability: Applicability::SelectedBranch { good: hash(2) },
        },
        claims,
        coverage: EnvelopeCoverage {
            rows: coverage_rows,
        },
    });
    let required_premises = leak([Premise::Qualification]);
    let reliance = leak(RelianceSubject {
        expected: RealizationIdentity {
            source: &*source,
            native_rules: &*native_rules,
            recipe: &*recipe,
            program: &*program,
        },
        subject: CovenantSubject {
            genesis: hash(1),
            configuration: &*configuration,
            constants: &*constants,
            applicability: Applicability::SelectedBranch { good: hash(2) },
        },
        interpretation: &*interpretation,
        place: &*place,
        required_premises,
        required_coverage: EnvelopeCoverage {
            rows: coverage_rows,
        },
    });
    let covered = leak([VerifiedCoverageRow {
        premise: Premise::Qualification,
        row: CoverageRow {
            form: &*form,
            active_native_rules: &*native_rules,
            constructor_bounds: &*bounds,
        },
    }]);
    let report = leak(VerificationReport {
        item_identity: &*evidence_identity,
        verification_rule: &*rule,
        requested: &*reliance,
        opened: &*opening,
        covered,
        remaining_assumptions: assumptions,
    });
    let policy = leak(PremisePolicy::<Carried<F, 16>>::unadmitted());
    let verifier = leak(VerifierAssociation::<Carried<F, 17>>::unadmitted());
    let request = leak(WarrantRequest {
        account: &*account,
        subject: &*reliance,
        policy: &*policy,
        verifier_association: &*verifier,
    });
    Fixture {
        request,
        account,
        reliance,
        report,
        policy,
        verifier,
        other_source: leak(Opaque::<F, 0>::new(99)),
        other_native_rules: leak(Opaque::<F, 1>::new(99)),
        other_recipe: leak(Opaque::<F, 2>::new(99)),
        other_program: leak(Opaque::<F, 3>::new(99)),
        other_configuration: leak(Opaque::<F, 4>::new(99)),
        other_constants: leak(Opaque::<F, 5>::new(99)),
        domain,
        other_domain,
        other_form,
        opening,
    }
}

fn copy_identity<N: WarrantNativeTypes>(
    identity: &RealizationIdentity<'static, N>,
) -> RealizationIdentity<'static, N> {
    RealizationIdentity {
        source: identity.source,
        native_rules: identity.native_rules,
        recipe: identity.recipe,
        program: identity.program,
    }
}
fn copy_subject<N: WarrantNativeTypes>(
    subject: &CovenantSubject<'static, N>,
) -> CovenantSubject<'static, N> {
    let applicability = match &subject.applicability {
        Applicability::SelectedBranch { good } => Applicability::SelectedBranch { good: *good },
        Applicability::ConfiguredRule { domain } => {
            Applicability::ConfiguredRule { domain: *domain }
        }
    };
    CovenantSubject {
        genesis: subject.genesis,
        configuration: subject.configuration,
        constants: subject.constants,
        applicability,
    }
}
fn copy_account<N: WarrantNativeTypes>(
    account: &RealizationAccount<'static, N>,
) -> RealizationAccount<'static, N> {
    RealizationAccount {
        identity: copy_identity(&account.identity),
        subject: copy_subject(&account.subject),
        claims: account.claims,
        coverage: EnvelopeCoverage {
            rows: account.coverage.rows,
        },
    }
}
fn copy_reliance<N: WarrantNativeTypes>(
    subject: &RelianceSubject<'static, N>,
) -> RelianceSubject<'static, N> {
    RelianceSubject {
        expected: copy_identity(&subject.expected),
        subject: copy_subject(&subject.subject),
        interpretation: subject.interpretation,
        place: subject.place,
        required_premises: subject.required_premises,
        required_coverage: EnvelopeCoverage {
            rows: subject.required_coverage.rows,
        },
    }
}
fn altered<const F: u8, const B: bool>(
    fixture: &Fixture<F, B>,
    account: RealizationAccount<'static, Adapter<F, B>>,
    subject: RelianceSubject<'static, Adapter<F, B>>,
) -> &'static WarrantRequest<'static, Adapter<F, B>> {
    leak(WarrantRequest {
        account: leak(account),
        subject: leak(subject),
        policy: fixture.policy,
        verifier_association: fixture.verifier,
    })
}
fn run<const F: u8, const B: bool>(
    request: &'static WarrantRequest<'static, Adapter<F, B>>,
    ceilings: LocalCeilings,
) -> (WarrantOutcome, LocalUsage) {
    let mut adapter = Adapter::<F, B>;
    let answer = check_realization_use(request, &mut adapter, ceilings);
    assert!(ptr::eq(answer.request(), request));
    (answer.outcome(), answer.usage())
}

/// ´test:unit:warrant-roles-and-borrowing´
#[test]
fn warrant_roles_and_borrowing() {
    // (´verif:lwvalues:roles´)
    fn family<const F: u8>() {
        let fixture = fixture::<F, true>();
        clear_counts();
        let mut adapter = Adapter::<F, true>;
        let answer = check_realization_use(fixture.request, &mut adapter, limits());
        assert_eq!(
            answer.outcome(),
            WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
        );
        assert!(ptr::eq(answer.request(), fixture.request));
        assert!(ptr::eq(answer.request().account, fixture.account));
        assert!(ptr::eq(answer.request().subject, fixture.reliance));
        assert!(ptr::eq(fixture.report.requested, fixture.reliance));
        assert!(!answer.request().policy.is_admitted());
        assert!(!answer.request().verifier_association.is_admitted());
        assert!(EQUALITY_CALLS.with(Cell::get) > 0);
        assert_eq!(verifier_calls(), (0, 0));

        let mut account = copy_account(fixture.account);
        account.identity.source = leak(Opaque::<F, 0>::new(1));
        account.identity.native_rules = leak(Opaque::<F, 1>::new(2));
        account.identity.recipe = leak(Opaque::<F, 2>::new(3));
        account.identity.program = leak(Opaque::<F, 3>::new(4));
        account.subject.configuration = leak(Opaque::<F, 4>::new(5));
        account.subject.constants = leak(Opaque::<F, 5>::new(6));
        assert!(!ptr::eq(
            account.identity.source,
            fixture.reliance.expected.source
        ));
        assert!(!ptr::eq(
            account.subject.constants,
            fixture.reliance.subject.constants
        ));
        let distinct = altered(&fixture, account, copy_reliance(fixture.reliance));
        assert_eq!(
            run(distinct, limits()).0,
            WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
        );
    }
    family::<1>();
    family::<2>();
}

/// ´test:unit:warrant-reasons-through-public-entry´
#[test]
fn warrant_reasons_through_public_entry() {
    // (´verif:lwcheck:reasons´)
    let f = fixture::<1, true>();
    clear_counts();
    assert_eq!(
        run(f.request, limits()).0,
        WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
    );
    assert_eq!(verifier_calls(), (0, 0));

    let original = &f.account.claims[0];
    let mut account = copy_account(f.account);
    account.claims = leak([
        ClaimBasis {
            premise: original.premise,
            status: original.status,
            assumptions: original.assumptions,
            evidence: original.evidence,
        },
        ClaimBasis {
            premise: original.premise,
            status: original.status,
            assumptions: original.assumptions,
            evidence: original.evidence,
        },
    ]);
    let request = altered(&f, account, copy_reliance(f.reliance));
    assert_eq!(
        run(request, limits()).0,
        WarrantOutcome::Refused(WarrantRefused::DuplicateClaim(Premise::Qualification))
    );

    let mut reliance = copy_reliance(f.reliance);
    reliance.required_premises = leak([Premise::Spending]);
    let request = altered(&f, copy_account(f.account), reliance);
    assert_eq!(
        run(request, limits()).0,
        WarrantOutcome::Need(WarrantNeed::MissingClaim(Premise::Spending))
    );

    let row = &f.account.coverage.rows[0];
    let mut reliance = copy_reliance(f.reliance);
    reliance.required_coverage = EnvelopeCoverage {
        rows: leak([CoverageRow {
            form: f.other_form,
            active_native_rules: row.active_native_rules,
            constructor_bounds: row.constructor_bounds,
        }]),
    };
    let request = altered(&f, copy_account(f.account), reliance);
    assert_eq!(
        run(request, limits()).0,
        WarrantOutcome::Need(WarrantNeed::MissingCoverage(0))
    );

    for field in [
        SubjectField::Source,
        SubjectField::NativeRules,
        SubjectField::Recipe,
        SubjectField::Program,
        SubjectField::Genesis,
        SubjectField::Configuration,
        SubjectField::Constants,
        SubjectField::Applicability,
    ] {
        let mut reliance = copy_reliance(f.reliance);
        match field {
            SubjectField::Source => reliance.expected.source = f.other_source,
            SubjectField::NativeRules => reliance.expected.native_rules = f.other_native_rules,
            SubjectField::Recipe => reliance.expected.recipe = f.other_recipe,
            SubjectField::Program => reliance.expected.program = f.other_program,
            SubjectField::Genesis => reliance.subject.genesis = hash(99),
            SubjectField::Configuration => reliance.subject.configuration = f.other_configuration,
            SubjectField::Constants => reliance.subject.constants = f.other_constants,
            SubjectField::Applicability => {
                reliance.subject.applicability = Applicability::SelectedBranch { good: hash(99) }
            }
        }
        let request = altered(&f, copy_account(f.account), reliance);
        assert_eq!(
            run(request, limits()).0,
            WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(field))
        );
    }

    let mut reliance = copy_reliance(f.reliance);
    reliance.subject.applicability = Applicability::ConfiguredRule { domain: f.domain };
    let request = altered(&f, copy_account(f.account), reliance);
    assert_eq!(
        run(request, limits()).0,
        WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Applicability
        ))
    );
    let mut account = copy_account(f.account);
    account.subject.applicability = Applicability::ConfiguredRule { domain: f.domain };
    let mut reliance = copy_reliance(f.reliance);
    reliance.subject.applicability = Applicability::ConfiguredRule {
        domain: f.other_domain,
    };
    let request = altered(&f, account, reliance);
    assert_eq!(
        run(request, limits()).0,
        WarrantOutcome::Refused(WarrantRefused::ContradictorySubject(
            SubjectField::Applicability
        ))
    );

    let no_source_bound = fixture::<1, false>();
    clear_counts();
    assert_eq!(
        run(no_source_bound.request, limits()).0,
        WarrantOutcome::Need(WarrantNeed::EqualityBound(EqualityRole::Source))
    );
    assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);
    assert_eq!(verifier_calls(), (0, 0));

    for status in [ClaimStatus::Assumed, ClaimStatus::Supported] {
        for supplied_opening in [false, true] {
            let evidence = &original.evidence[0];
            let altered_evidence = leak([EvidenceItem {
                kind: evidence.kind,
                identity: evidence.identity,
                opening: supplied_opening.then_some(f.opening),
                subject: evidence.subject,
                verification_rule: evidence.verification_rule,
                coverage: EnvelopeCoverage {
                    rows: evidence.coverage.rows,
                },
            }]);
            let mut account = copy_account(f.account);
            account.claims = leak([ClaimBasis {
                premise: original.premise,
                status,
                assumptions: original.assumptions,
                evidence: altered_evidence,
            }]);
            let request = altered(&f, account, copy_reliance(f.reliance));
            clear_counts();
            assert_eq!(
                run(request, limits()).0,
                WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
            );
            assert_eq!(verifier_calls(), (0, 0));
        }
    }
}

/// ´test:unit:warrant-budget-stops-unpaid-work´
#[test]
fn warrant_budget_stops_unpaid_work() {
    // (´verif:lwcheck:budget´)
    let f = fixture::<1, true>();
    for dimension in [
        Dimension::InputBytes,
        Dimension::WorkUnits,
        Dimension::TemporaryBytes,
    ] {
        let mut ceiling = limits();
        match dimension {
            Dimension::InputBytes => ceiling.input_bytes = 0,
            Dimension::WorkUnits => ceiling.work_units = 0,
            Dimension::TemporaryBytes => ceiling.temporary_bytes = 0,
            _ => unreachable!(),
        }
        clear_counts();
        assert_eq!(
            run(f.request, ceiling).0,
            WarrantOutcome::AllowanceSpent {
                dimension,
                reason: ChargeReason::Exhausted
            }
        );
        assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);
        assert_eq!(verifier_calls(), (0, 0));
    }
    let mut ceiling = limits();
    ceiling.work_units = 9;
    clear_counts();
    assert_eq!(
        run(f.request, ceiling).0,
        WarrantOutcome::AllowanceSpent {
            dimension: Dimension::WorkUnits,
            reason: ChargeReason::Exhausted
        }
    );
    assert_eq!(EQUALITY_CALLS.with(Cell::get), 0);
    assert_eq!(verifier_calls(), (0, 0));

    let mut budget = LocalBudget::new(limits());
    budget.input(2).unwrap();
    budget.reserve_work(3).unwrap();
    budget.reserve_temp(17).unwrap();
    budget.reserve_resident(5).unwrap();
    budget.reserve_output(4).unwrap();
    let mut adapter = Adapter::<1, true>;
    let first = check_realization_use_with_budget(f.request, &mut adapter, &mut budget);
    assert_eq!(
        first.outcome(),
        WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
    );
    let first_usage = first.usage();
    let second = check_realization_use_with_budget(f.request, &mut adapter, &mut budget);
    assert_eq!(
        second.outcome(),
        WarrantOutcome::Need(WarrantNeed::PolicyAdmission)
    );
    let final_usage = second.usage();
    assert!(final_usage.input_bytes > first_usage.input_bytes);
    assert!(final_usage.work_units > first_usage.work_units);
    assert_eq!(final_usage.temporary_bytes, 17);
    assert!(final_usage.temporary_high_water > 17);
    assert_eq!(final_usage.resident_bytes, 5);
    assert_eq!(final_usage.output_bytes, 4);
    assert_eq!(verifier_calls(), (0, 0));

    let mut overflow = LocalBudget::new(LocalCeilings {
        work_units: u64::MAX,
        ..limits()
    });
    overflow.usage.work_units = u64::MAX;
    let answer = check_realization_use_with_budget(f.request, &mut adapter, &mut overflow);
    assert_eq!(
        answer.outcome(),
        WarrantOutcome::AllowanceSpent {
            dimension: Dimension::WorkUnits,
            reason: ChargeReason::Unrepresentable
        }
    );
    assert_eq!(answer.usage().temporary_bytes, 0);
}

/// ´test:unit:warrant-answer-retains-grounds´
#[test]
fn warrant_answer_retains_grounds() {
    // (´verif:lwcheck:grounds´)
    let f = fixture::<1, true>();
    let mut adapter = Adapter::<1, true>;
    let answer = check_realization_use(f.request, &mut adapter, limits());
    assert!(same_answer_grounds(&answer, f.request));
    let other = altered(&f, copy_account(f.account), copy_reliance(f.reliance));
    assert!(!same_answer_grounds(&answer, other));
    #[cfg(debug_assertions)]
    {
        assert!(
            std::panic::catch_unwind(|| {
                let _ = make_answer(
                    f.request,
                    other,
                    LocalUsage::default(),
                    WarrantOutcome::Need(WarrantNeed::PolicyAdmission),
                );
            })
            .is_err()
        );
    }
}
