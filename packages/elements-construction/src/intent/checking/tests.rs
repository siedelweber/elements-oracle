//! Focused public intake checks (´verif:richeck:version´) (´verif:richeck:roles´) (´verif:richeck:operands´).

use super::super::values::{RequestIntakeOutcome, SuppliedDeclarationView};
use super::*;
use crate::amounts::UnsignedMagnitude;
use elements_oracle::border::{FamilyVersion, LocalCeilings};
use elements_witness_types::{NativeAsset, TransactionId};

struct Opaque;
struct Native;

impl ConstructionNativeTypes for Native {
    type RequestedContext = Opaque;
    type NativeSpendIntent = Opaque;
    type FundingAssociation = Opaque;
    type IssuanceIntent = Opaque;
    type LineageIntent = Opaque;
    type LineageConstants = Opaque;
}

fn ceilings() -> LocalCeilings {
    LocalCeilings {
        input_bytes: 100_000,
        work_units: 100_000,
        temporary_bytes: 100_000,
        resident_bytes: 100_000,
        output_bytes: 100_000,
    }
}

fn subject(tx: u8, index: u64) -> OutputSubject {
    OutputSubject::new(TransactionId::from_bytes([tx; 32]), index)
}

fn asset(value: u8) -> NativeAsset {
    NativeAsset::from_bytes([value; 32])
}

fn make_funding<'a>(opaque: &'a Opaque, inputs: &'a [OutputSubject]) -> FundingView<'a, Native> {
    FundingView {
        association: Some(opaque),
        inputs: Some(inputs),
        fee_asset: Some(asset(1)),
        maximum_fee: Some(UnsignedMagnitude::from_bytes(&[0, 0])),
        change: Some(&[]),
    }
}

fn common<'a>(
    opaque: &'a Opaque,
    funding: &'a FundingView<'a, Native>,
    limits: &'a LocalCeilings,
    declaration: Option<&'a DeclarationIntentView>,
    placement: PlacementView<'a, Native>,
) -> CommonIntentView<'a, Native> {
    CommonIntentView {
        context: Some(opaque),
        destination: Some(opaque),
        funding: Some(funding),
        placement: Some(placement),
        declaration,
        limits,
    }
}

fn production() -> FamilyVersion {
    FamilyVersion {
        major: 0,
        minor: 0,
        patch: 0,
    }
}

fn assert_role_conflict(
    primary: OutputSubject,
    funding_inputs: &[OutputSubject],
    handles: &[OutputSubject],
    sources: &[OutputSubject],
    earlier: RoleOccurrence,
    later: RoleOccurrence,
) {
    let opaque = Opaque;
    let limits = ceilings();
    let funding = make_funding(&opaque, funding_inputs);
    let intersection = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(handles),
        sources: Some(sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&[1])),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&[1])),
        surplus: Some(&[]),
    };
    let movement = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&intersection)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([9; 32])),
        unit: Some(primary),
    };
    let mut charge = ConstructionCharge::new(ceilings());
    match check_movement_intent(&movement, &mut charge).outcome() {
        RequestIntakeOutcome::Refused(reason) => assert_eq!(
            *reason,
            RequestIntakeRefusal::ConflictingInputs(earlier, later)
        ),
        _ => panic!("expected conflicting roles"),
    }
}

/// ´test:unit:request-intake-version´
#[test]
fn request_intake_version() {
    // (´verif:richeck:version´)
    let opaque = Opaque;
    let limits = ceilings();
    let inputs = [subject(1, 0)];
    let funding = make_funding(&opaque, &inputs);
    let declaration = DeclarationIntentView {
        word: Some([9; 32]),
        version: Some(production()),
    };
    let issuance = SuppliedIssuanceView {
        common: common(
            &opaque,
            &funding,
            &limits,
            Some(&declaration),
            PlacementView::OutsideLineage,
        ),
        issuing: Some(subject(2, 0)),
        contract_field: Some(&[3; 32]),
    };
    let mut charge = ConstructionCharge::new(ceilings());
    assert!(matches!(
        check_issuance_intent(&issuance, &mut charge).outcome(),
        RequestIntakeOutcome::IntentChecked(_)
    ));
    let movement = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::OutsideLineage,
        ),
        asset: Some(asset(2)),
        issuance: Some(TransactionId::from_bytes([4; 32])),
        unit: Some(subject(2, 0)),
    };
    assert!(matches!(
        check_movement_intent(&movement, &mut charge).outcome(),
        RequestIntakeOutcome::IntentChecked(_)
    ));
    let movement_with_declaration = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            Some(&declaration),
            PlacementView::OutsideLineage,
        ),
        asset: Some(asset(2)),
        issuance: Some(TransactionId::from_bytes([4; 32])),
        unit: Some(subject(2, 0)),
    };
    assert!(matches!(
        check_movement_intent(&movement_with_declaration, &mut charge).outcome(),
        RequestIntakeOutcome::IntentChecked(_)
    ));
    let declaration_ok = SuppliedDeclarationView {
        context: Some(&opaque),
        word: Some([9; 32]),
        version: Some(production()),
        funding: Some(&funding),
        placement: DeclarationPlacementView::AtIssuance {
            intent: Some(&opaque),
            issuing: Some(subject(2, 0)),
            contract_field: Some(&[3; 32]),
            destination: Some(&opaque),
        },
        limits: &limits,
    };
    assert!(matches!(
        check_declaration_intent(&declaration_ok, &mut charge).outcome(),
        RequestIntakeOutcome::IntentChecked(_)
    ));
    for bad in [
        FamilyVersion {
            major: 1,
            ..production()
        },
        FamilyVersion {
            minor: 1,
            ..production()
        },
        FamilyVersion {
            patch: 1,
            ..production()
        },
        FamilyVersion {
            patch: u64::MAX,
            ..production()
        },
    ] {
        let declaration = DeclarationIntentView {
            word: Some([9; 32]),
            version: Some(bad),
        };
        let issuance_bad = SuppliedIssuanceView {
            common: common(
                &opaque,
                &funding,
                &limits,
                Some(&declaration),
                PlacementView::OutsideLineage,
            ),
            issuing: Some(inputs[0]),
            contract_field: Some(&[3; 32]),
        };
        assert!(matches!(
            check_issuance_intent(&issuance_bad, &mut charge).outcome(),
            RequestIntakeOutcome::Refused(RequestIntakeRefusal::BadVersion)
        ));
        let movement_bad = SuppliedMovementView {
            common: common(
                &opaque,
                &funding,
                &limits,
                Some(&declaration),
                PlacementView::OutsideLineage,
            ),
            asset: Some(asset(2)),
            issuance: Some(TransactionId::from_bytes([4; 32])),
            unit: Some(inputs[0]),
        };
        assert!(matches!(
            check_movement_intent(&movement_bad, &mut charge).outcome(),
            RequestIntakeOutcome::Refused(RequestIntakeRefusal::BadVersion)
        ));
        let declaration_view = SuppliedDeclarationView {
            context: Some(&opaque),
            word: Some([9; 32]),
            version: Some(bad),
            funding: Some(&funding),
            placement: DeclarationPlacementView::AtIssuance {
                intent: Some(&opaque),
                issuing: Some(subject(2, 0)),
                contract_field: Some(&[3; 32]),
                destination: Some(&opaque),
            },
            limits: &limits,
        };
        assert!(matches!(
            check_declaration_intent(&declaration_view, &mut charge).outcome(),
            RequestIntakeOutcome::Refused(RequestIntakeRefusal::BadVersion)
        ));
    }
    let missing = SuppliedIssuanceView {
        common: common(
            &opaque,
            &funding,
            &limits,
            Some(&declaration),
            PlacementView::OutsideLineage,
        ),
        issuing: None,
        contract_field: Some(&[3; 32]),
    };
    assert!(matches!(
        check_issuance_intent(&missing, &mut charge).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::MissingOperand(Field::Issuing))
    ));
    let bad_declaration = DeclarationIntentView {
        word: Some([9; 32]),
        version: Some(FamilyVersion {
            patch: 1,
            ..production()
        }),
    };
    let missing_early = SuppliedIssuanceView {
        common: common(
            &opaque,
            &funding,
            &limits,
            Some(&bad_declaration),
            PlacementView::OutsideLineage,
        ),
        issuing: None,
        contract_field: Some(&[3; 32]),
    };
    assert!(matches!(
        check_issuance_intent(&missing_early, &mut charge).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::MissingOperand(Field::Issuing))
    ));
    let late_intersection = IntersectionView {
        intent: None,
        constants: None,
        handles: None,
        sources: None,
        selected_asset: None,
        requested_asset: None,
        fixed_deposit: None,
        requested_deposit: None,
        surplus: None,
    };
    let late_missing = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            Some(&bad_declaration),
            PlacementView::Intersection(Some(&late_intersection)),
        ),
        asset: Some(asset(2)),
        issuance: Some(TransactionId::from_bytes([4; 32])),
        unit: Some(subject(2, 0)),
    };
    assert!(matches!(
        check_movement_intent(&late_missing, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::BadVersion)
    ));
    let mut tight = ConstructionCharge::new(LocalCeilings {
        input_bytes: 0,
        ..ceilings()
    });
    assert!(matches!(
        check_movement_intent(&movement, &mut tight).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::AllowanceSpent(Dimension::InputBytes, _))
    ));
    assert_eq!(tight.usage().input_bytes, 0);
    let zero_limits = LocalCeilings {
        input_bytes: 0,
        work_units: 0,
        temporary_bytes: 0,
        resident_bytes: 0,
        output_bytes: 0,
    };
    let carried_zero = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &zero_limits,
            None,
            PlacementView::OutsideLineage,
        ),
        asset: Some(asset(2)),
        issuance: Some(TransactionId::from_bytes([4; 32])),
        unit: Some(subject(2, 0)),
    };
    let mut same_tight = ConstructionCharge::new(LocalCeilings {
        input_bytes: 0,
        ..ceilings()
    });
    assert!(matches!(
        check_movement_intent(&carried_zero, &mut same_tight).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::AllowanceSpent(Dimension::InputBytes, _))
    ));
}

/// ´test:unit:request-intake-roles´
#[test]
fn request_intake_roles() {
    // (´verif:richeck:roles´)
    let opaque = Opaque;
    let limits = ceilings();
    let primary = subject(1, u64::MAX);
    let inputs = [subject(1, u64::MAX - 1), subject(2, u64::MAX)];
    let funding = make_funding(&opaque, &inputs);
    let issuance = SuppliedIssuanceView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::OutsideLineage,
        ),
        issuing: Some(primary),
        contract_field: Some(&[0; 32]),
    };
    let mut charge = ConstructionCharge::new(ceilings());
    assert!(matches!(
        check_issuance_intent(&issuance, &mut charge).outcome(),
        RequestIntakeOutcome::IntentChecked(_)
    ));
    let repeated = [inputs[0], inputs[0]];
    let funding = make_funding(&opaque, &repeated);
    let declaration = SuppliedDeclarationView {
        context: Some(&opaque),
        word: Some([0; 32]),
        version: Some(production()),
        funding: Some(&funding),
        placement: DeclarationPlacementView::OnPath {
            asset: Some(asset(1)),
            issuance: Some(TransactionId::from_bytes([3; 32])),
            unit: Some(primary),
            destination: Some(&opaque),
        },
        limits: &limits,
    };
    assert!(matches!(
        check_declaration_intent(&declaration, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::ConflictingInputs(
            RoleOccurrence {
                role: Role::Funding,
                index: 0
            },
            RoleOccurrence {
                role: Role::Funding,
                index: 1
            }
        ))
    ));
    let funding = make_funding(&opaque, &inputs);
    let handles = [subject(3, 0), inputs[1]];
    let sources = [subject(4, 0), handles[0]];
    let intersection = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&[1])),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&[1])),
        surplus: Some(&[]),
    };
    let movement = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&intersection)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([5; 32])),
        unit: Some(primary),
    };
    assert!(matches!(
        check_movement_intent(&movement, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::ConflictingInputs(
            RoleOccurrence {
                role: Role::Funding,
                index: 1
            },
            RoleOccurrence {
                role: Role::Handle,
                index: 1
            }
        ))
    ));
    let r = |role, index| RoleOccurrence { role, index };
    let a = subject(6, 0);
    let b = subject(7, 0);
    let c = subject(8, 0);
    assert_role_conflict(
        primary,
        &[primary],
        &[],
        &[],
        r(Role::Unit, 0),
        r(Role::Funding, 0),
    );
    assert_role_conflict(
        primary,
        &[],
        &[primary],
        &[],
        r(Role::Unit, 0),
        r(Role::Handle, 0),
    );
    assert_role_conflict(
        primary,
        &[],
        &[],
        &[primary],
        r(Role::Unit, 0),
        r(Role::Source, 0),
    );
    assert_role_conflict(
        primary,
        &[a],
        &[a],
        &[],
        r(Role::Funding, 0),
        r(Role::Handle, 0),
    );
    assert_role_conflict(
        primary,
        &[a],
        &[],
        &[a],
        r(Role::Funding, 0),
        r(Role::Source, 0),
    );
    assert_role_conflict(
        primary,
        &[],
        &[a, a],
        &[],
        r(Role::Handle, 0),
        r(Role::Handle, 1),
    );
    assert_role_conflict(
        primary,
        &[],
        &[a],
        &[a],
        r(Role::Handle, 0),
        r(Role::Source, 0),
    );
    assert_role_conflict(
        primary,
        &[],
        &[],
        &[a, a],
        r(Role::Source, 0),
        r(Role::Source, 1),
    );
    assert_role_conflict(
        primary,
        &[a, b, c],
        &[subject(10, 0)],
        &[b],
        r(Role::Funding, 1),
        r(Role::Source, 0),
    );
    let mut tight = ConstructionCharge::new(ceilings());
    let before = check_issuance_intent(&issuance, &mut tight)
        .usage()
        .work_units;
    let mut limited = ConstructionCharge::new(LocalCeilings {
        work_units: before - 1,
        ..ceilings()
    });
    assert!(matches!(
        check_issuance_intent(&issuance, &mut limited).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::AllowanceSpent(Dimension::WorkUnits, _))
    ));
}

/// ´test:unit:request-intake-operands´
#[test]
fn request_intake_operands() {
    // (´verif:richeck:operands´)
    let opaque = Opaque;
    let limits = ceilings();
    let funding = make_funding(&opaque, &[]);
    let handles: [OutputSubject; 0] = [];
    let sources: [OutputSubject; 0] = [];
    let wide = [1, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    let padded = [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    let intersection = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&wide)),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&padded)),
        surplus: Some(&[]),
    };
    let movement = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&intersection)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([1; 32])),
        unit: Some(subject(1, 0)),
    };
    let mut charge = ConstructionCharge::new(ceilings());
    let first = check_movement_intent(&movement, &mut charge);
    assert!(matches!(
        first.outcome(),
        RequestIntakeOutcome::IntentChecked(value)
            if matches!(value.view(), RequestView::Movement(original) if core::ptr::eq(*original, &movement))
    ));
    assert_eq!(first.usage().temporary_bytes, 0);
    let first_input = first.usage().input_bytes;
    let second = check_movement_intent(&movement, &mut charge);
    assert!(second.usage().input_bytes > first_input);
    assert!(second.usage().temporary_high_water >= first.usage().temporary_high_water);
    let mismatch = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(2)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&wide)),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&padded)),
        surplus: Some(&[]),
    };
    let mismatch_view = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&mismatch)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([1; 32])),
        unit: Some(subject(1, 0)),
    };
    assert!(matches!(
        check_movement_intent(&mismatch_view, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::InvalidIntent(Field::RequestedAsset))
    ));
    let missing_constants = IntersectionView {
        intent: Some(&opaque),
        constants: None,
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&wide)),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&padded)),
        surplus: Some(&[]),
    };
    let missing_view = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&missing_constants)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([1; 32])),
        unit: Some(subject(1, 0)),
    };
    assert!(matches!(
        check_movement_intent(&missing_view, &mut charge).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::MissingOperand(Field::LineageConstants))
    ));
    let declaration = SuppliedDeclarationView {
        context: Some(&opaque),
        word: Some([0; 32]),
        version: Some(production()),
        funding: Some(&funding),
        placement: DeclarationPlacementView::AtIssuance {
            intent: Some(&opaque),
            issuing: None,
            contract_field: None,
            destination: Some(&opaque),
        },
        limits: &limits,
    };
    assert!(matches!(
        check_declaration_intent(&declaration, &mut charge).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::MissingOperand(Field::Issuing))
    ));
    let missing_contract = SuppliedDeclarationView {
        context: Some(&opaque),
        word: Some([0; 32]),
        version: Some(production()),
        funding: Some(&funding),
        placement: DeclarationPlacementView::AtIssuance {
            intent: Some(&opaque),
            issuing: Some(subject(2, 0)),
            contract_field: None,
            destination: Some(&opaque),
        },
        limits: &limits,
    };
    assert!(matches!(
        check_declaration_intent(&missing_contract, &mut charge).outcome(),
        RequestIntakeOutcome::Need(RequestIntakeNeed::MissingOperand(Field::ContractField))
    ));
    let bad_deposit = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&wide)),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&[2])),
        surplus: Some(&[]),
    };
    let deposit_view = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&bad_deposit)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([1; 32])),
        unit: Some(subject(1, 0)),
    };
    assert!(matches!(
        check_movement_intent(&deposit_view, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::InvalidIntent(Field::RequestedDeposit))
    ));
    let zero_deposit = IntersectionView {
        intent: Some(&opaque),
        constants: Some(&opaque),
        handles: Some(&handles),
        sources: Some(&sources),
        selected_asset: Some(asset(1)),
        requested_asset: Some(asset(1)),
        fixed_deposit: Some(UnsignedMagnitude::from_bytes(&[0])),
        requested_deposit: Some(UnsignedMagnitude::from_bytes(&[])),
        surplus: Some(&[]),
    };
    let zero_view = SuppliedMovementView {
        common: common(
            &opaque,
            &funding,
            &limits,
            None,
            PlacementView::Intersection(Some(&zero_deposit)),
        ),
        asset: Some(asset(1)),
        issuance: Some(TransactionId::from_bytes([1; 32])),
        unit: Some(subject(1, 0)),
    };
    assert!(matches!(
        check_movement_intent(&zero_view, &mut charge).outcome(),
        RequestIntakeOutcome::Refused(RequestIntakeRefusal::InvalidIntent(Field::FixedDeposit))
    ));
}
