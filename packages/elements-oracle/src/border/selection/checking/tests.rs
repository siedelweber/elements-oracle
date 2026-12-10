//! Public-call selection cases (´verif:scverify:cases´).

use super::*;
use crate::border::{Applicability, WarrantNativeTypes};
use core::cell::Cell;
use elements_witness_types::{BlockHash, NativeAsset};

macro_rules! role {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        struct $name(u8);
    };
}
role!(Configuration);
role!(Constants);
role!(Interpretation);
role!(Reading);
role!(Record);
role!(Naming);
role!(Premises);
role!(Account);
role!(Origin);
role!(Claim);
role!(Scope);

struct Counted;
thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}
fn tracked<T: Eq>(left: &T, right: &T) -> bool {
    CALLS.with(|count| count.set(count.get() + 1));
    left == right
}

impl WarrantNativeTypes for Counted {
    type SourceIdentity = ();
    type NativeRulesIdentity = ();
    type RecipeIdentity = ();
    type ProgramIdentity = ();
    type ConfigurationIdentity = Configuration;
    type Constants = Constants;
    type RuleDomain = ();
    type Form = ();
    type ConstructorBounds = ();
    type Interpretation = Interpretation;
    type Place = ();
    type EvidenceIdentity = ();
    type Opening = ();
    type EvidenceSubject = ();
    type VerificationRule = ();
    type AssumptionSubject = ();
    type PolicyAdmission = ();
    type VerifierAdmission = ();
    fn same_source(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_native_rules(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_recipe(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_program(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_configuration(a: &Configuration, b: &Configuration) -> bool {
        tracked(a, b)
    }
    fn same_constants(a: &Constants, b: &Constants) -> bool {
        tracked(a, b)
    }
    fn same_rule_domain(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_form(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
    fn same_constructor_bounds(a: &(), b: &()) -> bool {
        tracked(a, b)
    }
}
impl SelectionNativeTypes for Counted {
    type ReadingProfile = Reading;
    type RecordRecipe = Record;
    type NamingRecipe = Naming;
    type PremiseClaims = Premises;
    type PremiseAccount = Account;
    type PendingOrigin = Origin;
    type Claim = Claim;
    type Scope = Scope;
    fn same_interpretation(a: &Interpretation, b: &Interpretation) -> bool {
        tracked(a, b)
    }
    fn same_reading_profile(a: &Reading, b: &Reading) -> bool {
        tracked(a, b)
    }
    fn same_record_recipe(a: &Record, b: &Record) -> bool {
        tracked(a, b)
    }
    fn same_naming_recipe(a: &Naming, b: &Naming) -> bool {
        tracked(a, b)
    }
    fn same_premise_claims(a: &Premises, b: &Premises) -> bool {
        tracked(a, b)
    }
    fn same_pending_origin(a: &Origin, b: &Origin) -> bool {
        tracked(a, b)
    }
    fn same_scope(a: &Scope, b: &Scope) -> bool {
        tracked(a, b)
    }
}

static CONFIG_A: Configuration = Configuration(1);
static CONFIG_B: Configuration = Configuration(2);
static CONSTANTS_A: Constants = Constants(1);
static CONSTANTS_B: Constants = Constants(2);
static INTERPRETATION_A: Interpretation = Interpretation(1);
static INTERPRETATION_B: Interpretation = Interpretation(2);
static READING_A: Reading = Reading(1);
static READING_B: Reading = Reading(2);
static RECORD_A: Record = Record(1);
static RECORD_B: Record = Record(2);
static NAMING_A: Naming = Naming(1);
static NAMING_B: Naming = Naming(2);
static PREMISES_A: Premises = Premises(1);
static PREMISES_B: Premises = Premises(2);
static ACCOUNT_A: Account = Account(1);
static ACCOUNT_B: Account = Account(2);
static ORIGIN_A: Origin = Origin(1);
static ORIGIN_B: Origin = Origin(2);
static CLAIM_A: Claim = Claim(1);
static SCOPE_A: Scope = Scope(1);
static SCOPE_B: Scope = Scope(2);

#[derive(Default)]
struct Case {
    missing: Option<(SelectionLocation, SelectionRole)>,
    also_missing: Option<(SelectionLocation, SelectionRole)>,
    missing_projection: bool,
    unsupported: Option<SelectionRole>,
    support_other: bool,
    claim_different: Option<SelectionRole>,
    scope_different: Option<SelectionRole>,
    original_different: Option<SelectionRole>,
    original_scope_other: bool,
    replacement: bool,
    intent_pending: bool,
    claim_pending: bool,
    claim_tag_pending: bool,
    scope_pending: bool,
    scope_tag_pending: bool,
    original_pending: bool,
    original_tag_pending: bool,
    other_account: bool,
    other_applicability: bool,
}

fn marker(pending: bool, different: bool) -> MarkerSelection<'static, Counted> {
    if pending {
        MarkerSelection::PendingOrigin(if different { &ORIGIN_B } else { &ORIGIN_A })
    } else {
        MarkerSelection::Selected(NativeAsset::from_bytes([if different { 2 } else { 1 }; 32]))
    }
}

fn selection_values(
    missing: [Option<SelectionRole>; 2],
    different: Option<SelectionRole>,
    pending: bool,
) -> SelectionValues<'static, Counted> {
    let has = |role| !missing.contains(&Some(role));
    let alt = |role| different == Some(role);
    SelectionValues {
        genesis: has(SelectionRole::Genesis)
            .then(|| BlockHash::from_bytes([if alt(SelectionRole::Genesis) { 2 } else { 1 }; 32])),
        marker: has(SelectionRole::Marker).then(|| marker(pending, alt(SelectionRole::Marker))),
        burn: has(SelectionRole::Burn)
            .then(|| NativeAsset::from_bytes([if alt(SelectionRole::Burn) { 2 } else { 1 }; 32])),
        configuration: has(SelectionRole::Configuration).then_some(
            if alt(SelectionRole::Configuration) {
                &CONFIG_B
            } else {
                &CONFIG_A
            },
        ),
        interpretation: has(SelectionRole::Interpretation).then_some(
            if alt(SelectionRole::Interpretation) {
                &INTERPRETATION_B
            } else {
                &INTERPRETATION_A
            },
        ),
        constants: has(SelectionRole::Constants).then_some(if alt(SelectionRole::Constants) {
            &CONSTANTS_B
        } else {
            &CONSTANTS_A
        }),
        premises: has(SelectionRole::Premises).then_some(if alt(SelectionRole::Premises) {
            &PREMISES_B
        } else {
            &PREMISES_A
        }),
        reading_profile: has(SelectionRole::ReadingProfile).then_some(
            if alt(SelectionRole::ReadingProfile) {
                &READING_B
            } else {
                &READING_A
            },
        ),
        record_recipe: has(SelectionRole::RecordRecipe).then_some(
            if alt(SelectionRole::RecordRecipe) {
                &RECORD_B
            } else {
                &RECORD_A
            },
        ),
        naming_recipe: has(SelectionRole::NamingRecipe).then_some(
            if alt(SelectionRole::NamingRecipe) {
                &NAMING_B
            } else {
                &NAMING_A
            },
        ),
    }
}

fn claim_values(
    missing: [Option<SelectionRole>; 2],
    different: Option<SelectionRole>,
    pending: bool,
) -> ClaimValues<'static, Counted> {
    let has = |role| !missing.contains(&Some(role));
    let alt = |role| different == Some(role);
    ClaimValues {
        genesis: has(SelectionRole::Genesis)
            .then(|| BlockHash::from_bytes([if alt(SelectionRole::Genesis) { 2 } else { 1 }; 32])),
        marker: has(SelectionRole::Marker).then(|| marker(pending, alt(SelectionRole::Marker))),
        burn: has(SelectionRole::Burn)
            .then(|| NativeAsset::from_bytes([if alt(SelectionRole::Burn) { 2 } else { 1 }; 32])),
        configuration: has(SelectionRole::Configuration).then_some(
            if alt(SelectionRole::Configuration) {
                &CONFIG_B
            } else {
                &CONFIG_A
            },
        ),
        interpretation: has(SelectionRole::Interpretation).then_some(
            if alt(SelectionRole::Interpretation) {
                &INTERPRETATION_B
            } else {
                &INTERPRETATION_A
            },
        ),
        constants: has(SelectionRole::Constants).then_some(if alt(SelectionRole::Constants) {
            &CONSTANTS_B
        } else {
            &CONSTANTS_A
        }),
        premises: has(SelectionRole::Premises).then_some(if alt(SelectionRole::Premises) {
            &PREMISES_B
        } else {
            &PREMISES_A
        }),
        reading_profile: has(SelectionRole::ReadingProfile).then_some(
            if alt(SelectionRole::ReadingProfile) {
                &READING_B
            } else {
                &READING_A
            },
        ),
    }
}

fn at(case: &Case, location: SelectionLocation) -> [Option<SelectionRole>; 2] {
    [case.missing, case.also_missing]
        .map(|entry| entry.and_then(|(found, role)| (found == location).then_some(role)))
}

fn run(case: &Case) -> (SelectionOutcome, usize) {
    let intent_values = selection_values(
        at(case, SelectionLocation::Intent),
        None,
        case.intent_pending,
    );
    let claim_values = claim_values(
        at(case, SelectionLocation::Applicability),
        case.claim_different,
        case.claim_pending,
    );
    let scope_values = selection_values(
        at(case, SelectionLocation::Scope),
        case.scope_different,
        case.scope_pending,
    );
    let original_values = selection_values(
        at(case, SelectionLocation::Original),
        case.original_different,
        case.original_pending,
    );
    let support = SelectionSupport::<Counted> {
        interpretation: (!at(case, SelectionLocation::Support)
            .contains(&Some(SelectionRole::Interpretation)))
        .then_some(if case.support_other {
            &INTERPRETATION_B
        } else {
            &INTERPRETATION_A
        }),
        status: case.unsupported.map_or(
            SelectionSupportStatus::Supported,
            SelectionSupportStatus::Unsupported,
        ),
    };
    let applicability_basis = if case.other_applicability {
        Applicability::<Counted>::ConfiguredRule { domain: &() }
    } else {
        Applicability::<Counted>::SelectedBranch {
            good: BlockHash::from_bytes([1; 32]),
        }
    };
    let claim = if case.claim_tag_pending {
        SelectionClaim::PendingOrigin
    } else {
        SelectionClaim::Complete(&CLAIM_A)
    };
    let association = ClaimAssociation {
        claim: (!at(case, SelectionLocation::Applicability).contains(&Some(SelectionRole::Claim)))
            .then_some(claim),
        applicability: (!at(case, SelectionLocation::Applicability)
            .contains(&Some(SelectionRole::Applicability)))
        .then_some(&applicability_basis),
        premise_account: (!at(case, SelectionLocation::Applicability)
            .contains(&Some(SelectionRole::PremiseAccount)))
        .then_some(if case.other_account {
            &ACCOUNT_B
        } else {
            &ACCOUNT_A
        }),
        values: &claim_values,
    };
    let scope = if case.scope_tag_pending {
        ScopeAssociation::PendingOrigin {
            values: &scope_values,
        }
    } else {
        ScopeAssociation::Complete {
            scope: &SCOPE_A,
            values: &scope_values,
        }
    };
    let original = if case.original_tag_pending {
        ScopeAssociation::PendingOrigin {
            values: &original_values,
        }
    } else {
        ScopeAssociation::Complete {
            scope: if case.original_scope_other {
                &SCOPE_B
            } else {
                &SCOPE_A
            },
            values: &original_values,
        }
    };
    let intent = SelectionIntent {
        values: &intent_values,
        change: if case.replacement {
            SelectionChange::Replacement {
                original: (!at(case, SelectionLocation::Original)
                    .contains(&Some(SelectionRole::Original)))
                .then_some(&original),
            }
        } else {
            SelectionChange::Initial
        },
    };
    let basis = AvailableSelectionBasis {
        support: (!(at(case, SelectionLocation::Support).contains(&Some(SelectionRole::Support))
            && case.missing_projection))
            .then_some(&support),
        applicability: (!(at(case, SelectionLocation::Applicability)
            .contains(&Some(SelectionRole::Applicability))
            && case.missing_projection))
            .then_some(&association),
        scope: (!(at(case, SelectionLocation::Scope).contains(&Some(SelectionRole::Scope))
            && case.missing_projection))
            .then_some(&scope),
    };
    CALLS.with(|count| count.set(0));
    let answer = check_selection(&intent, &basis);
    assert!(core::ptr::eq(answer.intent(), &intent));
    assert!(core::ptr::eq(answer.basis(), &basis));
    let calls = CALLS.with(Cell::get);
    (answer.outcome(), calls)
}

#[test]
/// ´test:unit:missing-selection-roles-before-comparisons´
fn missing_selection_roles_before_comparisons() {
    let roles = [
        SelectionRole::Genesis,
        SelectionRole::Marker,
        SelectionRole::Burn,
        SelectionRole::Configuration,
        SelectionRole::Interpretation,
        SelectionRole::Constants,
        SelectionRole::Premises,
        SelectionRole::ReadingProfile,
        SelectionRole::RecordRecipe,
        SelectionRole::NamingRecipe,
    ];
    let claim_roles = &roles[..8];
    for location in [
        SelectionLocation::Intent,
        SelectionLocation::Applicability,
        SelectionLocation::Scope,
        SelectionLocation::Original,
    ] {
        let list = if location == SelectionLocation::Applicability {
            claim_roles
        } else {
            &roles[..]
        };
        for &role in list {
            let case = Case {
                missing: Some((location, role)),
                unsupported: Some(SelectionRole::Support),
                replacement: true,
                ..Case::default()
            };
            assert_eq!(
                run(&case),
                (
                    SelectionOutcome::Need(SelectionNeed::Missing(location, role)),
                    0
                )
            );
        }
    }
    for (location, role, projection) in [
        (SelectionLocation::Support, SelectionRole::Support, true),
        (
            SelectionLocation::Support,
            SelectionRole::Interpretation,
            false,
        ),
        (
            SelectionLocation::Applicability,
            SelectionRole::Applicability,
            true,
        ),
        (
            SelectionLocation::Applicability,
            SelectionRole::Claim,
            false,
        ),
        (
            SelectionLocation::Applicability,
            SelectionRole::Applicability,
            false,
        ),
        (
            SelectionLocation::Applicability,
            SelectionRole::PremiseAccount,
            false,
        ),
        (SelectionLocation::Scope, SelectionRole::Scope, true),
        (SelectionLocation::Original, SelectionRole::Original, false),
    ] {
        let case = Case {
            missing: Some((location, role)),
            missing_projection: projection,
            unsupported: Some(SelectionRole::Support),
            replacement: true,
            ..Case::default()
        };
        assert_eq!(
            run(&case),
            (
                SelectionOutcome::Need(SelectionNeed::Missing(location, role)),
                0
            )
        );
    }

    // (´tab:sccheck:precedence´) Two absent roles expose the order within
    // each value row as well as the order of the five presence rows.
    for location in [
        SelectionLocation::Intent,
        SelectionLocation::Applicability,
        SelectionLocation::Scope,
        SelectionLocation::Original,
    ] {
        let list = if location == SelectionLocation::Applicability {
            claim_roles
        } else {
            &roles[..]
        };
        for pair in list.windows(2) {
            let case = Case {
                missing: Some((location, pair[0])),
                also_missing: Some((location, pair[1])),
                replacement: true,
                ..Case::default()
            };
            assert_eq!(
                run(&case),
                (
                    SelectionOutcome::Need(SelectionNeed::Missing(location, pair[0])),
                    0
                )
            );
        }
    }
    for (first, second, projection) in [
        (
            (SelectionLocation::Intent, SelectionRole::NamingRecipe),
            (SelectionLocation::Support, SelectionRole::Support),
            true,
        ),
        (
            (SelectionLocation::Support, SelectionRole::Support),
            (SelectionLocation::Support, SelectionRole::Interpretation),
            true,
        ),
        (
            (SelectionLocation::Support, SelectionRole::Interpretation),
            (SelectionLocation::Applicability, SelectionRole::Claim),
            false,
        ),
        (
            (
                SelectionLocation::Applicability,
                SelectionRole::Applicability,
            ),
            (SelectionLocation::Applicability, SelectionRole::Claim),
            true,
        ),
        (
            (SelectionLocation::Applicability, SelectionRole::Claim),
            (
                SelectionLocation::Applicability,
                SelectionRole::Applicability,
            ),
            false,
        ),
        (
            (
                SelectionLocation::Applicability,
                SelectionRole::Applicability,
            ),
            (
                SelectionLocation::Applicability,
                SelectionRole::PremiseAccount,
            ),
            false,
        ),
        (
            (
                SelectionLocation::Applicability,
                SelectionRole::PremiseAccount,
            ),
            (SelectionLocation::Applicability, SelectionRole::Genesis),
            false,
        ),
        (
            (
                SelectionLocation::Applicability,
                SelectionRole::ReadingProfile,
            ),
            (SelectionLocation::Scope, SelectionRole::Scope),
            true,
        ),
        (
            (SelectionLocation::Scope, SelectionRole::Scope),
            (SelectionLocation::Scope, SelectionRole::Genesis),
            true,
        ),
        (
            (SelectionLocation::Scope, SelectionRole::NamingRecipe),
            (SelectionLocation::Original, SelectionRole::Original),
            false,
        ),
        (
            (SelectionLocation::Original, SelectionRole::Original),
            (SelectionLocation::Original, SelectionRole::Genesis),
            false,
        ),
    ] {
        let case = Case {
            missing: Some(first),
            also_missing: Some(second),
            missing_projection: projection,
            replacement: true,
            ..Case::default()
        };
        assert_eq!(
            run(&case),
            (
                SelectionOutcome::Need(SelectionNeed::Missing(first.0, first.1)),
                0
            )
        );
    }
}

#[test]
/// ´test:unit:support-and-proposed-agreement-order´
fn support_and_proposed_agreement_order() {
    let unsupported = Case {
        unsupported: Some(SelectionRole::Configuration),
        support_other: true,
        ..Case::default()
    };
    assert_eq!(
        run(&unsupported),
        (
            SelectionOutcome::Need(SelectionNeed::Unsupported(SelectionRole::Configuration)),
            0
        )
    );
    let support = Case {
        support_other: true,
        claim_different: Some(SelectionRole::Genesis),
        ..Case::default()
    };
    assert_eq!(
        run(&support).0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Support,
            SelectionRole::Interpretation
        ))
    );
    for role in [
        SelectionRole::Genesis,
        SelectionRole::Marker,
        SelectionRole::Burn,
        SelectionRole::Configuration,
        SelectionRole::Interpretation,
        SelectionRole::Constants,
        SelectionRole::Premises,
        SelectionRole::ReadingProfile,
    ] {
        let case = Case {
            claim_different: Some(role),
            scope_different: Some(SelectionRole::Genesis),
            replacement: true,
            original_pending: true,
            ..Case::default()
        };
        assert_eq!(
            run(&case).0,
            SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
                SelectionLocation::Applicability,
                role
            ))
        );
    }
    for role in [
        SelectionRole::Genesis,
        SelectionRole::Marker,
        SelectionRole::Burn,
        SelectionRole::Configuration,
        SelectionRole::Interpretation,
        SelectionRole::Constants,
        SelectionRole::Premises,
        SelectionRole::ReadingProfile,
        SelectionRole::RecordRecipe,
        SelectionRole::NamingRecipe,
    ] {
        let case = Case {
            scope_different: Some(role),
            replacement: true,
            original_pending: true,
            ..Case::default()
        };
        assert_eq!(
            run(&case).0,
            SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
                SelectionLocation::Scope,
                role
            ))
        );
    }
}

#[test]
/// ´test:unit:pending-markers-and-replacement´
fn pending_markers_and_replacement() {
    let claim = Case {
        claim_tag_pending: true,
        ..Case::default()
    };
    assert_eq!(
        run(&claim).0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Applicability,
            SelectionRole::Marker
        ))
    );
    let scope = Case {
        scope_tag_pending: true,
        ..Case::default()
    };
    assert_eq!(
        run(&scope).0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Scope,
            SelectionRole::Marker
        ))
    );
    let original = Case {
        replacement: true,
        original_pending: true,
        original_different: Some(SelectionRole::Constants),
        ..Case::default()
    };
    assert_eq!(
        run(&original).0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Original,
            SelectionRole::Marker
        ))
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::SelectionConsistent
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            original_different: Some(SelectionRole::Constants),
            original_scope_other: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::SelectionConsistent
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            original_different: Some(SelectionRole::Constants),
            ..Case::default()
        })
        .0,
        SelectionOutcome::Refused(SelectionRefused::RebindingScope)
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            original_scope_other: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Scope,
            SelectionRole::Scope
        ))
    );
    let pending = Case {
        intent_pending: true,
        claim_pending: true,
        claim_tag_pending: true,
        scope_pending: true,
        scope_tag_pending: true,
        ..Case::default()
    };
    assert_eq!(run(&pending).0, SelectionOutcome::PendingOrigin);
    assert_eq!(
        run(&Case {
            claim_different: Some(SelectionRole::Constants),
            scope_different: Some(SelectionRole::Genesis),
            ..pending
        })
        .0,
        SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(
            SelectionLocation::Applicability,
            SelectionRole::Constants
        ))
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            original_pending: true,
            original_tag_pending: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::SelectionConsistent
    );
    assert_eq!(
        run(&Case {
            replacement: true,
            original_different: Some(SelectionRole::Constants),
            intent_pending: true,
            claim_pending: true,
            claim_tag_pending: true,
            scope_pending: true,
            scope_tag_pending: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::PendingOrigin
    );
}

#[test]
/// ´test:unit:carried-grounds-do-not-rebind´
fn carried_grounds_do_not_rebind() {
    assert_eq!(
        run(&Case {
            other_account: true,
            replacement: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::SelectionConsistent
    );
    assert_eq!(
        run(&Case {
            other_applicability: true,
            replacement: true,
            ..Case::default()
        })
        .0,
        SelectionOutcome::SelectionConsistent
    );
}

struct Bare(u8);
struct Unbounded;
impl WarrantNativeTypes for Unbounded {
    type SourceIdentity = Bare;
    type NativeRulesIdentity = Bare;
    type RecipeIdentity = Bare;
    type ProgramIdentity = Bare;
    type ConfigurationIdentity = Bare;
    type Constants = Bare;
    type RuleDomain = Bare;
    type Form = Bare;
    type ConstructorBounds = Bare;
    type Interpretation = Bare;
    type Place = Bare;
    type EvidenceIdentity = Bare;
    type Opening = Bare;
    type EvidenceSubject = Bare;
    type VerificationRule = Bare;
    type AssumptionSubject = Bare;
    type PolicyAdmission = Bare;
    type VerifierAdmission = Bare;
    fn same_source(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_native_rules(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_recipe(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_program(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_configuration(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_constants(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_rule_domain(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_form(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_constructor_bounds(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
}
impl SelectionNativeTypes for Unbounded {
    type ReadingProfile = Bare;
    type RecordRecipe = Bare;
    type NamingRecipe = Bare;
    type PremiseClaims = Bare;
    type PremiseAccount = Bare;
    type PendingOrigin = Bare;
    type Claim = Bare;
    type Scope = Bare;
    fn same_interpretation(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_reading_profile(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_record_recipe(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_naming_recipe(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_premise_claims(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_pending_origin(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
    fn same_scope(a: &Bare, b: &Bare) -> bool {
        a.0 == b.0
    }
}

#[test]
/// ´test:unit:opaque-roles-need-no-derived-bounds´
fn opaque_roles_need_no_derived_bounds() {
    let value = Bare(1);
    let selection = SelectionValues::<Unbounded> {
        genesis: Some(BlockHash::from_bytes([1; 32])),
        marker: Some(MarkerSelection::PendingOrigin(&value)),
        burn: Some(NativeAsset::from_bytes([1; 32])),
        configuration: Some(&value),
        interpretation: Some(&value),
        constants: Some(&value),
        premises: Some(&value),
        reading_profile: Some(&value),
        record_recipe: Some(&value),
        naming_recipe: Some(&value),
    };
    let claim_values = ClaimValues::<Unbounded> {
        genesis: selection.genesis,
        marker: Some(MarkerSelection::PendingOrigin(&value)),
        burn: selection.burn,
        configuration: Some(&value),
        interpretation: Some(&value),
        constants: Some(&value),
        premises: Some(&value),
        reading_profile: Some(&value),
    };
    let applicability = Applicability::<Unbounded>::SelectedBranch {
        good: BlockHash::from_bytes([1; 32]),
    };
    let claim = ClaimAssociation {
        claim: Some(SelectionClaim::PendingOrigin),
        applicability: Some(&applicability),
        premise_account: Some(&value),
        values: &claim_values,
    };
    let scope = ScopeAssociation::PendingOrigin { values: &selection };
    let support = SelectionSupport {
        interpretation: Some(&value),
        status: SelectionSupportStatus::Supported,
    };
    let intent = SelectionIntent {
        values: &selection,
        change: SelectionChange::Initial,
    };
    let basis = AvailableSelectionBasis {
        support: Some(&support),
        applicability: Some(&claim),
        scope: Some(&scope),
    };
    assert_eq!(
        check_selection(&intent, &basis).outcome(),
        SelectionOutcome::PendingOrigin
    );
}
