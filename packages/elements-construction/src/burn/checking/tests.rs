use core::cell::Cell;
use core::ptr;
use elements_oracle::border::{Dimension, FamilyVersion, LocalCeilings};
use elements_witness_types::NativeAsset;

use super::*;
use crate::burn::port::{InputCredit, IssuanceCredit, OutputDebit, PortCallCharge};
use crate::burn::values::{BurnEffect, ChangeIntentView, InputIntent};

thread_local! {
    static COMPARISONS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Opaque<const F: u8, const R: u8>([u8; 8]);

impl<const F: u8, const R: u8> Opaque<F, R> {
    const fn new(byte: u8) -> Self {
        Self([byte; 8])
    }
}

fn same<T: PartialEq>(left: &T, right: &T) -> bool {
    COMPARISONS.with(|count| count.set(count.get() + 1));
    left == right
}

struct Adapter<const F: u8, const PORT: bool, const EQ: bool> {
    report: Option<&'static BurnReport<'static, Self>>,
    calls: Cell<usize>,
}

impl<const F: u8, const PORT: bool, const EQ: bool> BurnNativeTypes for Adapter<F, PORT, EQ> {
    type Context = Opaque<F, 0>;
    type Placement = Opaque<F, 1>;
    type Funding = Opaque<F, 2>;
    type Input = Opaque<F, 3>;
    type InputRole = Opaque<F, 4>;
    type Destination = Opaque<F, 5>;
    type Script = Opaque<F, 6>;
    type Output = Opaque<F, 7>;
    type Payload = Opaque<F, 8>;
    type Candidate = Opaque<F, 9>;
    type Basis = Opaque<F, 10>;
    type IssuanceSubject = Opaque<F, 11>;
    type Admission = Opaque<F, 12>;

    fn context_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_context(a: &Self::Context, b: &Self::Context) -> bool {
        same(a, b)
    }
    fn placement_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_placement(a: &Self::Placement, b: &Self::Placement) -> bool {
        same(a, b)
    }
    fn funding_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_funding(a: &Self::Funding, b: &Self::Funding) -> bool {
        same(a, b)
    }
    fn input_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_input(a: &Self::Input, b: &Self::Input) -> bool {
        same(a, b)
    }
    fn input_role_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_input_role(a: &Self::InputRole, b: &Self::InputRole) -> bool {
        same(a, b)
    }
    fn destination_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_destination(a: &Self::Destination, b: &Self::Destination) -> bool {
        same(a, b)
    }
    fn candidate_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_candidate(a: &Self::Candidate, b: &Self::Candidate) -> bool {
        same(a, b)
    }
    fn basis_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_basis(a: &Self::Basis, b: &Self::Basis) -> bool {
        same(a, b)
    }
    fn issuance_subject_equality_bound() -> Option<usize> {
        EQ.then_some(8)
    }
    fn same_issuance_subject(a: &Self::IssuanceSubject, b: &Self::IssuanceSubject) -> bool {
        same(a, b)
    }
}

impl<const F: u8, const PORT: bool, const EQ: bool> BurnProducerPort for Adapter<F, PORT, EQ> {
    fn call_charge() -> Option<PortCallCharge> {
        PORT.then_some(PortCallCharge {
            input_bytes: 0,
            work_units: 8,
            temporary_bytes: 64,
            resident_bytes: 16,
            output_bytes: 16,
        })
    }

    fn report<'r>(
        &'r mut self,
        _: &SuppliedBurnView<'_, Self>,
    ) -> Result<&'r BurnReport<'r, Self>, ComponentNeed> {
        self.calls.set(self.calls.get() + 1);
        self.report.ok_or(ComponentNeed::MissingProduction)
    }
}

type TestAdapter<const F: u8> = Adapter<F, true, true>;

fn asset(byte: u8) -> NativeAsset {
    NativeAsset::from_bytes([byte; 32])
}
fn mag(bytes: &'static [u8]) -> UnsignedMagnitude<'static> {
    UnsignedMagnitude::from_bytes(bytes)
}
fn version() -> FamilyVersion {
    FamilyVersion {
        major: 0,
        minor: 0,
        patch: u64::MAX,
    }
}
fn limits() -> LocalCeilings {
    LocalCeilings {
        input_bytes: 10_000,
        work_units: 1_000_000,
        temporary_bytes: 10_000,
        resident_bytes: 10_000,
        output_bytes: 10_000,
    }
}
fn leak<T>(value: T) -> &'static mut T {
    Box::leak(Box::new(value))
}

struct Fixture<N: BurnNativeTypes + 'static> {
    view: &'static SuppliedBurnView<'static, N>,
    report: &'static BurnReport<'static, N>,
    alternate: &'static N::Basis,
    other_destination: &'static N::Destination,
    input: &'static N::Input,
    role: &'static N::InputRole,
    subject: &'static N::IssuanceSubject,
    output: &'static N::Output,
    payload: &'static N::Payload,
}

fn fixture<const F: u8, const P: bool, const E: bool>() -> Fixture<Adapter<F, P, E>> {
    let context = leak(Opaque::<F, 0>::new(1));
    let placement = leak(Opaque::<F, 1>::new(2));
    let funding = leak(Opaque::<F, 2>::new(3));
    let input = leak(Opaque::<F, 3>::new(4));
    let role = leak(Opaque::<F, 4>::new(5));
    let destination = leak(Opaque::<F, 5>::new(6));
    let other_destination = leak(Opaque::<F, 5>::new(7));
    let output = leak(Opaque::<F, 7>::new(8));
    let payload = leak(Opaque::<F, 8>::new(9));
    let candidate = leak(Opaque::<F, 9>::new(10));
    let basis = leak(Opaque::<F, 10>::new(11));
    let alternate = leak(Opaque::<F, 10>::new(12));
    let subject = leak(Opaque::<F, 11>::new(13));
    let effects = leak([BurnEffect {
        token: asset(1),
        amount: mag(&[3]),
        version: version(),
    }]);
    let inputs = leak([InputIntent {
        identity: &*input,
        role: &*role,
    }]);
    let changes = leak([ChangeIntentView {
        asset: asset(1),
        destination: &*destination,
    }]);
    let view = leak(SuppliedBurnView {
        context: &*context,
        placement: Some(&*placement),
        surrounding_placement: Some(&*placement),
        funding: &*funding,
        candidate: &*candidate,
        basis: &*basis,
        selected_beta: asset(1),
        burn_asset: asset(1),
        effects,
        inputs,
        change: changes,
        fee_asset: asset(1),
        maximum_fee: mag(&[1]),
    });
    let credits = leak([InputCredit {
        identity: &*input,
        role: &*role,
        asset: asset(1),
        amount: mag(&[4]),
    }]);
    let debits = leak([
        OutputDebit {
            position: 0,
            asset: asset(1),
            amount: mag(&[3]),
            role: OutputRole::Burn {
                effect_index: 0,
                token: asset(1),
                version: version(),
                output: &*output,
                payload: &*payload,
            },
        },
        OutputDebit {
            position: 1,
            asset: asset(1),
            amount: mag(&[1]),
            role: OutputRole::Fee,
        },
    ]);
    let report = leak(BurnReport {
        context: &*context,
        placement: &*placement,
        funding: &*funding,
        candidate: &*candidate,
        basis: &*basis,
        input_credits: credits,
        issuance_credits: &[],
        output_debits: debits,
    });
    Fixture {
        view,
        report,
        alternate,
        other_destination,
        input,
        role,
        subject,
        output,
        payload,
    }
}

fn copy_report<N: BurnNativeTypes>(report: &BurnReport<'static, N>) -> BurnReport<'static, N> {
    BurnReport {
        context: report.context,
        placement: report.placement,
        funding: report.funding,
        candidate: report.candidate,
        basis: report.basis,
        input_credits: report.input_credits,
        issuance_credits: report.issuance_credits,
        output_debits: report.output_debits,
    }
}

fn copy_view<N: BurnNativeTypes>(
    view: &SuppliedBurnView<'static, N>,
) -> SuppliedBurnView<'static, N> {
    SuppliedBurnView {
        context: view.context,
        placement: view.placement,
        surrounding_placement: view.surrounding_placement,
        funding: view.funding,
        candidate: view.candidate,
        basis: view.basis,
        selected_beta: view.selected_beta,
        burn_asset: view.burn_asset,
        effects: view.effects,
        inputs: view.inputs,
        change: view.change,
        fee_asset: view.fee_asset,
        maximum_fee: view.maximum_fee,
    }
}

fn run<const F: u8, const P: bool, const E: bool>(
    view: &'static SuppliedBurnView<'static, Adapter<F, P, E>>,
    report: Option<&'static BurnReport<'static, Adapter<F, P, E>>>,
    ceilings: LocalCeilings,
) -> (
    ComponentNeedOrRefused,
    usize,
    elements_oracle::border::LocalUsage,
) {
    let mut adapter = Adapter {
        report,
        calls: Cell::new(0),
    };
    let mut charge = ConstructionCharge::new(ceilings);
    let answer = check_burn_component(view, &mut adapter, &mut charge);
    let result = match answer.outcome() {
        ComponentOutcome::ComponentChecked(checked) => {
            assert!(!checked.is_admitted());
            ComponentNeedOrRefused::Checked
        }
        ComponentOutcome::ComponentRefused(reason) => ComponentNeedOrRefused::Refused(*reason),
        ComponentOutcome::ComponentNeed(reason) => ComponentNeedOrRefused::Need(*reason),
    };
    let usage = answer.usage();
    (result, adapter.calls.get(), usage)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ComponentNeedOrRefused {
    Checked,
    Refused(ComponentRefused),
    Need(ComponentNeed),
}

fn burn_row<const F: u8>(
    fixture: &Fixture<TestAdapter<F>>,
    position: u64,
    index: usize,
    token: NativeAsset,
    amount: UnsignedMagnitude<'static>,
    version: FamilyVersion,
) -> OutputDebit<'static, TestAdapter<F>> {
    OutputDebit {
        position,
        asset: asset(1),
        amount,
        role: OutputRole::Burn {
            effect_index: index,
            token,
            version,
            output: fixture.output,
            payload: fixture.payload,
        },
    }
}

fn fee_row<const F: u8>(
    position: u64,
    amount: UnsignedMagnitude<'static>,
) -> OutputDebit<'static, TestAdapter<F>> {
    OutputDebit {
        position,
        asset: asset(1),
        amount,
        role: OutputRole::Fee,
    }
}

fn run_report<const F: u8>(
    fixture: &Fixture<TestAdapter<F>>,
    report: BurnReport<'static, TestAdapter<F>>,
) -> ComponentNeedOrRefused {
    run(fixture.view, Some(leak(report)), limits()).0
}

/// ´test:unit:roles-and-borrowing´
#[test]
fn roles_and_borrowing() {
    // (´verif:bvalues:roles´)
    for bytes in [
        &[][..],
        &[0, 0][..],
        &[0, 0, 1][..],
        &[1, 0, 0, 0, 0, 0, 0, 0, 0][..],
    ] {
        assert_eq!(UnsignedMagnitude::from_bytes(bytes).as_bytes(), bytes);
    }
    fn check_family<const F: u8>() {
        let checked = fixture::<F, true, true>();
        let mut port = Adapter {
            report: Some(checked.report),
            calls: Cell::new(0),
        };
        let mut charge = ConstructionCharge::new(limits());
        let answer = check_burn_component(checked.view, &mut port, &mut charge);
        assert!(ptr::eq(answer.view(), checked.view));
        match answer.outcome() {
            ComponentOutcome::ComponentChecked(value) => {
                assert!(ptr::eq(value.view(), checked.view));
                assert!(ptr::eq(value.report(), checked.report));
                assert!(!value.is_admitted());
            }
            _ => panic!("balanced borrowed fixture must check"),
        }
    }
    check_family::<1>();
    check_family::<2>();
    assert!(!PortAdmission::<Opaque<1, 12>>::unadmitted().is_admitted());
}

/// ´test:unit:accounting-limits´
#[test]
fn accounting_limits() {
    // (´verif:bcharge:limits´)
    let f = fixture::<1, true, true>();
    let baseline = run(f.view, Some(f.report), limits());
    assert_eq!(baseline.0, ComponentNeedOrRefused::Checked);
    let mut adapter = Adapter {
        report: Some(f.report),
        calls: Cell::new(0),
    };
    let mut shared = ConstructionCharge::new(limits());
    shared.reserve_temp(17).unwrap();
    let prior = shared.usage();
    let answer = check_burn_component(f.view, &mut adapter, &mut shared);
    assert!(matches!(
        answer.outcome(),
        ComponentOutcome::ComponentChecked(_)
    ));
    assert_eq!(adapter.calls.get(), 1);
    assert_eq!(shared.usage().temporary_bytes, prior.temporary_bytes);
    assert!(shared.usage().temporary_high_water >= prior.temporary_high_water);
    shared.release_temp(17).unwrap();
    assert_eq!(shared.usage().temporary_bytes, 0);
    for dimension in [
        Dimension::InputBytes,
        Dimension::WorkUnits,
        Dimension::TemporaryBytes,
        Dimension::ResidentBytes,
        Dimension::OutputBytes,
    ] {
        let mut ceiling = limits();
        match dimension {
            Dimension::InputBytes => ceiling.input_bytes = baseline.2.input_bytes - 1,
            Dimension::WorkUnits => ceiling.work_units = baseline.2.work_units - 1,
            Dimension::TemporaryBytes => {
                ceiling.temporary_bytes = baseline.2.temporary_high_water - 1
            }
            Dimension::ResidentBytes => ceiling.resident_bytes = 15,
            Dimension::OutputBytes => ceiling.output_bytes = 15,
        }
        let result = run(f.view, Some(f.report), ceiling);
        assert_eq!(
            result.0,
            ComponentNeedOrRefused::Need(ComponentNeed::ExhaustedDimension(dimension))
        );
    }
    let missing_port = fixture::<1, false, true>();
    let result = run(missing_port.view, Some(missing_port.report), limits());
    assert_eq!(
        result.0,
        ComponentNeedOrRefused::Need(ComponentNeed::UnavailableChargeBound)
    );
    assert_eq!(result.1, 0);
    let prework = result.2.work_units;
    let mut ceiling = limits();
    ceiling.work_units = prework + 7;
    let before_port = run(f.view, Some(f.report), ceiling);
    assert_eq!(
        before_port.0,
        ComponentNeedOrRefused::Need(ComponentNeed::ExhaustedDimension(Dimension::WorkUnits))
    );
    assert_eq!(before_port.1, 0);
    let missing_eq = fixture::<1, true, false>();
    COMPARISONS.with(|count| count.set(0));
    let result = run(missing_eq.view, Some(missing_eq.report), limits());
    assert_eq!(
        result.0,
        ComponentNeedOrRefused::Need(ComponentNeed::UnavailableChargeBound)
    );
    assert_eq!(result.1, 0);
    COMPARISONS.with(|count| assert_eq!(count.get(), 0));
    COMPARISONS.with(|count| count.set(0));
    let _ = run(f.view, Some(f.report), limits());
    let full_comparisons = COMPARISONS.with(Cell::get);
    COMPARISONS.with(|count| count.set(0));
    let mut low = limits();
    // The port and two associations fit; the next eight-unit equality does not.
    low.work_units = prework + 34;
    let late = run(f.view, Some(f.report), low);
    assert_eq!(
        late.0,
        ComponentNeedOrRefused::Need(ComponentNeed::ExhaustedDimension(Dimension::WorkUnits))
    );
    assert_eq!(late.1, 1);
    assert!(COMPARISONS.with(Cell::get) < full_comparisons);
    assert_eq!(late.2.temporary_bytes, 0);
    assert_eq!(late.2.resident_bytes, 0);
    assert_eq!(late.2.output_bytes, 0);
    assert!(late.2.temporary_high_water > 0);
    assert!(late.2.resident_high_water > 0);
    let mut charge = ConstructionCharge::new(limits());
    charge.force_work(u64::MAX);
    assert_eq!(
        charge.reserve_work(1),
        Err(crate::accounting::ChargeFault::UnrepresentableCharge(
            Dimension::WorkUnits
        ))
    );
    assert_eq!(charge.usage().work_units, u64::MAX);
    let mut adapter = Adapter {
        report: Some(f.report),
        calls: Cell::new(0),
    };
    let mut shared = ConstructionCharge::new(limits());
    let first = check_burn_component(f.view, &mut adapter, &mut shared);
    assert!(matches!(
        first.outcome(),
        ComponentOutcome::ComponentChecked(_)
    ));
    let first_work = first.usage().work_units;
    let second = check_burn_component(f.view, &mut adapter, &mut shared);
    assert!(matches!(
        second.outcome(),
        ComponentOutcome::ComponentChecked(_)
    ));
    assert!(second.usage().work_units > first_work);
    assert_eq!(adapter.calls.get(), 2);
}

/// ´test:unit:intake-before-port´
#[test]
fn intake_before_port() {
    // (´verif:bcheck:intake´)
    let f = fixture::<1, true, true>();
    let mut view = copy_view(f.view);
    view.placement = None;
    assert_eq!(run(leak(view), Some(f.report), limits()).1, 0);
    let mut view = copy_view(f.view);
    view.surrounding_placement = Some(leak(Opaque::<1, 1>::new(99)));
    assert_eq!(
        run(leak(view), Some(f.report), limits()).0,
        ComponentNeedOrRefused::Refused(ComponentRefused::ConflictingIntent)
    );
    let mut view = copy_view(f.view);
    view.selected_beta = asset(99);
    assert_eq!(run(leak(view), Some(f.report), limits()).1, 0);
    let mut view = copy_view(f.view);
    view.effects = &[];
    assert_eq!(run(leak(view), Some(f.report), limits()).1, 0);
    for version in [
        FamilyVersion {
            major: 1,
            minor: 0,
            patch: 0,
        },
        FamilyVersion {
            major: 0,
            minor: 1,
            patch: 0,
        },
    ] {
        let mut view = copy_view(f.view);
        view.effects = leak([BurnEffect {
            token: asset(1),
            amount: mag(&[0, 3]),
            version,
        }]);
        assert_eq!(run(leak(view), Some(f.report), limits()).1, 0);
    }
    let mut view = copy_view(f.view);
    view.inputs = leak([
        InputIntent {
            identity: f.input,
            role: f.role,
        },
        InputIntent {
            identity: f.input,
            role: f.role,
        },
    ]);
    assert_eq!(run(leak(view), Some(f.report), limits()).1, 0);
    assert_eq!(
        run(f.view, Some(f.report), limits()).0,
        ComponentNeedOrRefused::Checked
    );
    let mut view = copy_view(f.view);
    view.effects = leak([BurnEffect {
        token: asset(1),
        amount: mag(&[0, 0, 3]),
        version: version(),
    }]);
    assert_eq!(
        run(leak(view), Some(f.report), limits()).0,
        ComponentNeedOrRefused::Checked
    );
    let mut view = copy_view(f.view);
    view.effects = leak([BurnEffect {
        token: asset(1),
        amount: mag(&[]),
        version: version(),
    }]);
    let mut report = copy_report(f.report);
    report.input_credits = leak([InputCredit {
        identity: f.input,
        role: f.role,
        asset: asset(1),
        amount: mag(&[1]),
    }]);
    report.output_debits = leak([
        burn_row(&f, 0, 0, asset(1), mag(&[0, 0]), version()),
        fee_row::<1>(1, mag(&[1])),
    ]);
    assert_eq!(
        run(leak(view), Some(leak(report)), limits()).0,
        ComponentNeedOrRefused::Checked
    );
}

/// ´test:unit:report-consistency´
#[test]
fn report_consistency() {
    // (´verif:bcheck:report´)
    let f = fixture::<1, true, true>();
    assert_eq!(
        run(f.view, Some(f.report), limits()).0,
        ComponentNeedOrRefused::Checked
    );
    assert_eq!(
        run(f.view, None, limits()).0,
        ComponentNeedOrRefused::Need(ComponentNeed::MissingProduction)
    );

    let mut report = copy_report(f.report);
    report.basis = f.alternate;
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Basis))
    );
    let mut report = copy_report(f.report);
    report.funding = leak(Opaque::<1, 2>::new(99));
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Funding))
    );

    for (token, amount, version, position, expected) in [
        (asset(2), mag(&[3]), version(), 0, ReportRole::Effect(0)),
        (asset(1), mag(&[4]), version(), 0, ReportRole::Effect(0)),
        (
            asset(1),
            mag(&[3]),
            FamilyVersion {
                major: 0,
                minor: 0,
                patch: 1,
            },
            0,
            ReportRole::Effect(0),
        ),
        (asset(1), mag(&[3]), version(), 1, ReportRole::Output(1)),
    ] {
        let mut report = copy_report(f.report);
        report.output_debits = leak([
            burn_row(&f, position, 0, token, amount, version),
            fee_row::<1>(1, mag(&[1])),
        ]);
        assert_eq!(
            run_report(&f, report),
            ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(expected))
        );
    }
    let mut report = copy_report(f.report);
    report.output_debits = leak([
        OutputDebit {
            position: 0,
            asset: asset(1),
            amount: mag(&[3]),
            role: OutputRole::Change {
                destination: f.other_destination,
            },
        },
        fee_row::<1>(1, mag(&[1])),
    ]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Change(
            0
        )))
    );

    let mut report = copy_report(f.report);
    report.output_debits = leak([fee_row::<1>(1, mag(&[1]))]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Effect(
            0
        )))
    );
    let mut report = copy_report(f.report);
    report.output_debits = leak([
        burn_row(&f, 0, 0, asset(1), mag(&[3]), version()),
        burn_row(&f, 2, 0, asset(1), mag(&[3]), version()),
        fee_row::<1>(1, mag(&[1])),
    ]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Effect(
            0
        )))
    );
    let mut report = copy_report(f.report);
    report.output_debits = leak([
        burn_row(&f, 0, 0, asset(1), mag(&[3]), version()),
        burn_row(&f, 2, 1, asset(1), mag(&[3]), version()),
        fee_row::<1>(1, mag(&[1])),
    ]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Effect(
            1
        )))
    );

    let mut report = copy_report(f.report);
    report.input_credits = leak([
        InputCredit {
            identity: f.input,
            role: f.role,
            asset: asset(1),
            amount: mag(&[4]),
        },
        InputCredit {
            identity: f.input,
            role: f.role,
            asset: asset(1),
            amount: mag(&[4]),
        },
    ]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Input(1)))
    );
    let mut report = copy_report(f.report);
    report.issuance_credits = leak([
        IssuanceCredit {
            subject: f.subject,
            asset: asset(1),
            amount: mag(&[0]),
        },
        IssuanceCredit {
            subject: f.subject,
            asset: asset(1),
            amount: mag(&[0]),
        },
    ]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(
            ReportRole::Issuance(1)
        ))
    );

    let mut view = copy_view(f.view);
    view.effects = leak([
        BurnEffect {
            token: asset(1),
            amount: mag(&[3]),
            version: version(),
        },
        BurnEffect {
            token: asset(1),
            amount: mag(&[3]),
            version: version(),
        },
    ]);
    let mut report = copy_report(f.report);
    report.input_credits = leak([InputCredit {
        identity: f.input,
        role: f.role,
        asset: asset(1),
        amount: mag(&[7]),
    }]);
    report.output_debits = leak([
        burn_row(&f, 0, 0, asset(1), mag(&[3]), version()),
        burn_row(&f, 2, 1, asset(1), mag(&[3]), version()),
        fee_row::<1>(1, mag(&[1])),
    ]);
    assert_eq!(
        run(leak(view), Some(leak(report)), limits()).0,
        ComponentNeedOrRefused::Checked
    );
}

/// ´test:unit:exact-balance´
#[test]
fn exact_balance() {
    // (´verif:bcheck:balance´)
    let f = fixture::<1, true, true>();
    assert_eq!(
        run(f.view, Some(f.report), limits()).0,
        ComponentNeedOrRefused::Checked
    );
    let original_credits = f.report.input_credits.as_ptr();
    let original_outputs = f.report.output_debits.as_ptr();
    let mut report = copy_report(f.report);
    report.input_credits = leak([InputCredit {
        identity: f.input,
        role: f.role,
        asset: asset(1),
        amount: mag(&[3]),
    }]);
    report.issuance_credits = leak([IssuanceCredit {
        subject: f.subject,
        asset: asset(2),
        amount: mag(&[1]),
    }]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Need(ComponentNeed::InsufficientFunds(asset(1)))
    );
    let mut report = copy_report(f.report);
    report.output_debits = leak([burn_row(&f, 0, 0, asset(1), mag(&[3]), version())]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Balance(
            asset(1)
        )))
    );
    let mut report = copy_report(f.report);
    report.input_credits = leak([InputCredit {
        identity: f.input,
        role: f.role,
        asset: asset(1),
        amount: mag(&[5]),
    }]);
    assert_eq!(
        run_report(&f, report),
        ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(ReportRole::Balance(
            asset(1)
        )))
    );
    for fee in [mag(&[0, 0, 1]), mag(&[2])] {
        let mut report = copy_report(f.report);
        report.output_debits = leak([
            burn_row(&f, 0, 0, asset(1), mag(&[3]), version()),
            fee_row::<1>(1, fee),
        ]);
        let outcome = run_report(&f, report);
        if fee.as_bytes().last() == Some(&1) {
            assert_eq!(outcome, ComponentNeedOrRefused::Checked);
        } else {
            assert_eq!(
                outcome,
                ComponentNeedOrRefused::Refused(ComponentRefused::InconsistentReport(
                    ReportRole::Fee
                ))
            );
        }
    }
    let mut view = copy_view(f.view);
    view.effects = leak([BurnEffect {
        token: asset(1),
        amount: mag(&[1, 0, 0, 0, 0, 0, 0, 0, 0]),
        version: version(),
    }]);
    view.maximum_fee = mag(&[0]);
    let mut report = copy_report(f.report);
    report.input_credits = leak([InputCredit {
        identity: f.input,
        role: f.role,
        asset: asset(1),
        amount: mag(&[255, 255, 255, 255, 255, 255, 255, 255]),
    }]);
    report.issuance_credits = leak([IssuanceCredit {
        subject: f.subject,
        asset: asset(1),
        amount: mag(&[1]),
    }]);
    report.output_debits = leak([burn_row(
        &f,
        0,
        0,
        asset(1),
        mag(&[1, 0, 0, 0, 0, 0, 0, 0, 0]),
        version(),
    )]);
    assert_eq!(
        run(leak(view), Some(leak(report)), limits()).0,
        ComponentNeedOrRefused::Checked
    );
    let mut ceiling = limits();
    ceiling.work_units = 300;
    let result = run(f.view, Some(f.report), ceiling);
    assert!(matches!(
        result.0,
        ComponentNeedOrRefused::Need(ComponentNeed::ExhaustedDimension(Dimension::WorkUnits))
    ));
    assert_eq!(f.report.input_credits.as_ptr(), original_credits);
    assert_eq!(f.report.output_debits.as_ptr(), original_outputs);
}

/// ´test:unit:assertions-retain-grounds´
#[test]
fn assertions_retain_grounds() {
    // (´verif:bcheck:grounds´)
    let f = fixture::<1, true, true>();
    let answer = run(f.view, Some(f.report), limits());
    assert_eq!(answer.0, ComponentNeedOrRefused::Checked);
    let other_view = leak(copy_view(f.view));
    assert!(!ptr::eq(other_view, f.view));
    let mut port = Adapter {
        report: Some(f.report),
        calls: Cell::new(0),
    };
    let mut charge = ConstructionCharge::new(limits());
    let checked = check_burn_component(f.view, &mut port, &mut charge);
    assert!(!same_answer_grounds(&checked, other_view, Some(f.report)));
    let row = AmountRow {
        asset: asset(1),
        amount: mag(&[1]),
        credit: true,
    };
    assert!(!amount_belongs_to(row, asset(2)));
    #[cfg(debug_assertions)]
    {
        assert!(
            std::panic::catch_unwind(|| {
                let outcome = ComponentOutcome::ComponentRefused(ComponentRefused::EmptyEffects);
                let _ = make_answer(f.view, other_view, None, charge.usage(), outcome);
            })
            .is_err()
        );
        assert!(std::panic::catch_unwind(|| assert_amount_belongs_to(row, asset(2))).is_err());
    }
}
