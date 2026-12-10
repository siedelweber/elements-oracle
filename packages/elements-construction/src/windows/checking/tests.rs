//! Public-call window boundary checks (´verif:wcverify:cases´).

use super::*;
use crate::intent::ConstructionNativeTypes;
use crate::preparation::ConstructionReportTypes;
use crate::storage::FailureScope;
use core::cell::Cell;
use elements_oracle::border::FamilyVersion;
use elements_witness_types::NativeAsset;

thread_local! {
    static CONTEXT_EQUALITIES: Cell<usize> = const { Cell::new(0) };
    static BASIS_EQUALITIES: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Context(u8);
#[derive(Clone, Copy, Eq, PartialEq)]
struct Issuance(u8);
#[derive(Clone, Copy, Eq, PartialEq)]
struct Subject(u8);
#[derive(Clone, Copy, Eq, PartialEq)]
struct Basis(u8);
struct Native;

impl ConstructionNativeTypes for Native {
    type RequestedContext = Context;
    type NativeSpendIntent = ();
    type FundingAssociation = ();
    type IssuanceIntent = Issuance;
    type LineageIntent = ();
    type LineageConstants = ();
}
impl ConstructionReportTypes for Native {
    type Candidate = ();
    type Basis = Basis;
    type Output = ();
    type Payload = ();
    type SpendCondition = ();
    type BindingAssociation = ();
    type EvidenceSubject = Subject;
    type LocatorAssociation = ();
    type Admission = ();
    fn same_context(a: &Context, b: &Context) -> bool {
        CONTEXT_EQUALITIES.with(|count| count.set(count.get() + 1));
        a == b
    }
    fn same_funding(_: &(), _: &()) -> bool {
        true
    }
    fn same_spend(_: &(), _: &()) -> bool {
        true
    }
    fn same_issuance(a: &Issuance, b: &Issuance) -> bool {
        a == b
    }
    fn same_candidate(_: &(), _: &()) -> bool {
        true
    }
    fn same_basis(a: &Basis, b: &Basis) -> bool {
        BASIS_EQUALITIES.with(|count| count.set(count.get() + 1));
        a == b
    }
}
impl WindowNativeTypes for Native {
    fn same_subject(a: &Subject, b: &Subject) -> bool {
        a == b
    }
}

const fn word(byte: u8) -> Word {
    [byte; 32]
}
static CONTEXT: Context = Context(1);
static OTHER_CONTEXT: Context = Context(2);
static ISSUANCE: Issuance = Issuance(1);
static OTHER_ISSUANCE: Issuance = Issuance(2);
static SCOPE: Basis = Basis(1);
static OTHER_SCOPE: Basis = Basis(2);
static MOVEMENT: Subject = Subject(1);
static PATH: Subject = Subject(2);
static ANCHOR: Subject = Subject(3);
static EQUAL_ANCHOR: Subject = Subject(3);
static CLOSED_A: Subject = Subject(4);
static CLOSED_B: Subject = Subject(5);
static OPEN: Subject = Subject(6);
static OTHER_OPEN: Subject = Subject(7);
static NAME: Word = word(9);
static S: [Word; 2] = [word(4), word(5)];
static ADD: [Word; 1] = [word(6)];
static DROP: [Word; 1] = [word(4)];
static OVERLAPPING: [Word; 2] = [word(5), word(4)];
static P: [Word; 1] = [word(5)];
static CLOSED_A_WORDS: [Word; 1] = [word(8)];
static CLOSED_B_WORDS: [Word; 1] = [word(7)];
static REQUEST_SUBJECT: BasisSubject<'static, Native> = BasisSubject::Existing {
    scope: &SCOPE,
    movement: &MOVEMENT,
    path: &PATH,
    anchor: WindowAnchor::Counted(&ANCHOR),
};
static SETS: [NamedWindowSet<'static, Native>; 1] = [NamedWindowSet {
    name: &NAME,
    association: Some(&ANCHOR),
    words: Some(&S),
}];
static CLOSED: [PendingWindowEntry<'static, Native>; 2] = [
    PendingWindowEntry {
        subject: Some(&CLOSED_A),
        preceding: Some(&ANCHOR),
        words: Some(&CLOSED_A_WORDS),
    },
    PendingWindowEntry {
        subject: Some(&CLOSED_B),
        preceding: Some(&CLOSED_A),
        words: Some(&CLOSED_B_WORDS),
    },
];
static OPEN_ENTRY: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&OPEN),
    preceding: Some(&CLOSED_B),
    words: Some(&P),
};
static EFFECTS: [WindowEffect<'static, Native>; 0] = [];
static UNRESOLVED: [WindowEffect<'static, Native>; 1] = [WindowEffect::Unresolved(&OTHER_OPEN)];
static WRONG_OPEN_WORDS: [Word; 2] = [word(5), word(9)];
static WRONG_OPEN_ENTRY: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&OPEN),
    preceding: Some(&CLOSED_B),
    words: Some(&WRONG_OPEN_WORDS),
};
static TWO_UNWANTED: [Word; 2] = [word(10), word(9)];
static TWO_UNWANTED_OPEN: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&OPEN),
    preceding: Some(&CLOSED_B),
    words: Some(&TWO_UNWANTED),
};
static BAD_LINK_ENTRY: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&OPEN),
    preceding: Some(&ANCHOR),
    words: Some(&P),
};
static REPEATED_CLOSED: [PendingWindowEntry<'static, Native>; 2] = [
    PendingWindowEntry {
        subject: Some(&CLOSED_A),
        preceding: Some(&ANCHOR),
        words: Some(&CLOSED_A_WORDS),
    },
    PendingWindowEntry {
        subject: Some(&CLOSED_A),
        preceding: Some(&CLOSED_A),
        words: Some(&CLOSED_B_WORDS),
    },
];
static SETS_EQUAL: [NamedWindowSet<'static, Native>; 2] = [
    NamedWindowSet {
        name: &NAME,
        association: Some(&ANCHOR),
        words: Some(&S),
    },
    NamedWindowSet {
        name: &NAME,
        association: Some(&ANCHOR),
        words: Some(&S),
    },
];
static SETS_CONFLICT: [NamedWindowSet<'static, Native>; 2] = [
    NamedWindowSet {
        name: &NAME,
        association: Some(&ANCHOR),
        words: Some(&S),
    },
    NamedWindowSet {
        name: &NAME,
        association: Some(&OTHER_OPEN),
        words: Some(&S),
    },
];
static SETS_WORD_CONFLICT: [NamedWindowSet<'static, Native>; 2] = [
    NamedWindowSet {
        name: &NAME,
        association: Some(&ANCHOR),
        words: Some(&S),
    },
    NamedWindowSet {
        name: &NAME,
        association: Some(&ANCHOR),
        words: Some(&P),
    },
];
static MISSING_ASSOC_SET: [NamedWindowSet<'static, Native>; 1] = [NamedWindowSet {
    name: &NAME,
    association: None,
    words: Some(&S),
}];
static MISSING_WORDS_SET: [NamedWindowSet<'static, Native>; 1] = [NamedWindowSet {
    name: &NAME,
    association: Some(&ANCHOR),
    words: None,
}];
static NAME_A: Word = word(1);
static NAME_B: Word = word(2);
static WORD_A: [Word; 1] = [word(4)];
static WORD_B: [Word; 1] = [word(5)];
static SETS_SHUFFLED: [NamedWindowSet<'static, Native>; 2] = [
    NamedWindowSet {
        name: &NAME_B,
        association: Some(&ANCHOR),
        words: Some(&WORD_B),
    },
    NamedWindowSet {
        name: &NAME_A,
        association: Some(&ANCHOR),
        words: Some(&WORD_A),
    },
];
static SETS_ORDERED: [NamedWindowSet<'static, Native>; 2] = [
    NamedWindowSet {
        name: &NAME_A,
        association: Some(&ANCHOR),
        words: Some(&WORD_A),
    },
    NamedWindowSet {
        name: &NAME_B,
        association: Some(&ANCHOR),
        words: Some(&WORD_B),
    },
];
static REVERSED_S: [Word; 2] = [word(5), word(4)];
static BAD_SCOPE_SUBJECT: BasisSubject<'static, Native> = BasisSubject::Existing {
    scope: &OTHER_SCOPE,
    movement: &MOVEMENT,
    path: &PATH,
    anchor: WindowAnchor::Counted(&ANCHOR),
};
static REPEATED_ANCHOR_OPEN: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&ANCHOR),
    preceding: Some(&CLOSED_B),
    words: Some(&P),
};
static REPEATED_CLOSED_OPEN: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&CLOSED_B),
    preceding: Some(&CLOSED_B),
    words: Some(&P),
};
static MISSING_CLOSED_SUBJECT: [PendingWindowEntry<'static, Native>; 1] = [PendingWindowEntry {
    subject: None,
    preceding: Some(&ANCHOR),
    words: Some(&CLOSED_A_WORDS),
}];
static MISSING_CLOSED_WORDS: [PendingWindowEntry<'static, Native>; 1] = [PendingWindowEntry {
    subject: Some(&CLOSED_A),
    preceding: Some(&ANCHOR),
    words: None,
}];
static REQUEST_CREATION_SUBJECT: BasisSubject<'static, Native> = BasisSubject::Creation {
    association: &ISSUANCE,
    path: &PATH,
    anchor: &ANCHOR,
};
static CREATION_OPEN: PendingWindowEntry<'static, Native> = PendingWindowEntry {
    subject: Some(&OPEN),
    preceding: Some(&ANCHOR),
    words: Some(&[]),
};

struct Fixture {
    intent: NextWindowIntent<'static, Native>,
    basis: WindowBasisView<'static, Native>,
    pending: PendingWindowView<'static, Native>,
}
impl Fixture {
    fn new() -> Self {
        Self {
            intent: NextWindowIntent {
                mode: Some(WindowMode::ExistingActor {
                    actor: Some(NativeAsset::from_bytes(word(1))),
                    starting: &S,
                }),
                context: Some(&CONTEXT),
                version: Some(FamilyVersion {
                    major: 0,
                    minor: 0,
                    patch: 0,
                }),
                pairing: Some(InterpretationPairing::KeyDocumentV0),
                basis: Some(&REQUEST_SUBJECT),
                selection: WindowSelection::SelectedOpen(&OPEN),
                expression: TargetExpression::Changes {
                    add: &ADD,
                    drop: &DROP,
                },
            },
            basis: WindowBasisView::Existing(ExistingWindowBasis {
                context: Some(&CONTEXT),
                subject: Some(&REQUEST_SUBJECT),
                actor: Some(NativeAsset::from_bytes(word(1))),
                recognized: true,
                complete: true,
                counted: Some(CountedSets::Counted {
                    subject: Some(&ANCHOR),
                    sets: Some(&SETS),
                }),
            }),
            pending: PendingWindowView::Supplied(PendingWindows {
                context: Some(&CONTEXT),
                actor: Some(ActorSubject::Existing(NativeAsset::from_bytes(word(1)))),
                basis: Some(&REQUEST_SUBJECT),
                complete: true,
                closed: Some(&CLOSED),
                open: Some(&OPEN_ENTRY),
                effects: Some(&EFFECTS),
            }),
        }
    }
    fn check(&self) -> NextWindowPlanAnswer<'_, Native> {
        check_next_window(&self.intent, &self.basis, &self.pending)
    }
}

#[test]
/// ´test:unit:complete-window-plan´
fn complete_window_plan() {
    let fixture = Fixture::new();
    let answer = fixture.check();
    assert!(core::ptr::eq(answer.intent(), &fixture.intent));
    assert!(core::ptr::eq(answer.basis(), &fixture.basis));
    assert!(core::ptr::eq(answer.pending(), &fixture.pending));
    let NextWindowOutcome::PlanConsistent(plan) = answer.outcome() else {
        panic!("expected plan");
    };
    assert_eq!(plan.starting(), Some(&S[..]));
    assert_eq!(plan.target(), &[word(5), word(6)]);
    assert_eq!(plan.remaining(), &[word(6)]);
    assert_eq!(plan.open(), &P);
    assert_eq!(plan.closed().len(), 2);
    assert!(core::ptr::eq(plan.closed()[0].subject(), &CLOSED_A));
    assert!(core::ptr::eq(plan.closed()[1].preceding(), &CLOSED_A));
    assert_eq!(plan.closed()[0].words(), &CLOSED_A_WORDS);
    assert_eq!(plan.closed()[1].words(), &CLOSED_B_WORDS);
}

#[test]
/// ´test:unit:subject-equality-across-distinct-storage´
fn subject_equality_across_distinct_storage() {
    let mut fixture = Fixture::new();
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&EQUAL_ANCHOR),
            sets: Some(&SETS),
        });
    }
    assert!(!core::ptr::eq(&ANCHOR, &EQUAL_ANCHOR));
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::PlanConsistent(_)
    ));
}

#[test]
/// ´test:unit:request-and-starting-precedence´
fn request_and_starting_precedence() {
    let mut fixture = Fixture::new();
    fixture.intent.context = None;
    fixture.intent.version = None;
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::MissingOperand(RequestRole::Context))
    ));
    fixture.intent.context = Some(&CONTEXT);
    fixture.intent.version = Some(FamilyVersion {
        major: 1,
        minor: 0,
        patch: 0,
    });
    fixture.basis = WindowBasisView::Missing(StartingRole::Projection);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::BadVersionOrPairing)
    ));
    fixture.intent.version = Some(FamilyVersion {
        major: 0,
        minor: 0,
        patch: 0,
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Projection))
    ));
    fixture.basis = WindowBasisView::Creation(CreationWindowBasis {
        context: None,
        subject: None,
        association: None,
        complete: false,
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::StartingBasis
        ))
    ));
}

#[test]
/// ´test:unit:target-and-pending-precedence´
fn target_and_pending_precedence() {
    let mut fixture = Fixture::new();
    fixture.intent.expression = TargetExpression::CompleteAndChanges {
        target: &S,
        add: &DROP,
        drop: &DROP,
    };
    fixture.pending = PendingWindowView::Missing(PendingRole::Projection);
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::Refused(NextWindowRefused::AddDropConflict(value)) if *value == word(4))
    );
    fixture.intent.expression = TargetExpression::CompleteAndChanges {
        target: &S,
        add: &OVERLAPPING,
        drop: &OVERLAPPING,
    };
    // (´alg:wccheck:target´) The first supplied overlap is 5, but 4 is least.
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::Refused(NextWindowRefused::AddDropConflict(value)) if *value == word(4))
    );
    fixture.intent.expression = TargetExpression::Changes {
        add: &ADD,
        drop: &DROP,
    };
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::PendingBasis(PendingRole::Projection))
    ));
    fixture.pending = PendingWindowView::Supplied(PendingWindows {
        context: Some(&OTHER_CONTEXT),
        actor: Some(ActorSubject::Existing(NativeAsset::from_bytes(word(1)))),
        basis: Some(&REQUEST_SUBJECT),
        complete: true,
        closed: Some(&CLOSED),
        open: Some(&OPEN_ENTRY),
        effects: Some(&EFFECTS),
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
}

#[test]
/// ´test:unit:reservation-failure-keeps-prior-result-and-operands´
fn reservation_failure_keeps_prior_result_and_operands() {
    let fixture = Fixture::new();
    let prior = fixture.check();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _scope = FailureScope::new(Some(2));
        let _ = fixture.check();
    }));
    let message = failure.expect_err("injected failure");
    let text = message
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| message.downcast_ref::<String>().map(String::as_str));
    assert_eq!(text, Some("unable to allocate more memory"));
    assert!(
        matches!(prior.outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target() == [word(5), word(6)])
    );
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::PlanConsistent(_)
    ));
}

#[test]
/// ´test:unit:request-role-order-and-mode´
fn request_role_order_and_mode() {
    let roles = [
        RequestRole::Mode,
        RequestRole::Context,
        RequestRole::ActorOrCreation,
        RequestRole::Version,
        RequestRole::Pairing,
        RequestRole::Basis,
    ];
    for role in roles {
        let mut fixture = Fixture::new();
        fixture.pending = PendingWindowView::Missing(PendingRole::Projection);
        fixture.intent.basis = None;
        match role {
            RequestRole::Mode => fixture.intent.mode = None,
            RequestRole::Context => fixture.intent.context = None,
            RequestRole::ActorOrCreation => {
                fixture.intent.mode = Some(WindowMode::ExistingActor {
                    actor: None,
                    starting: &S,
                })
            }
            RequestRole::Version => fixture.intent.version = None,
            RequestRole::Pairing => fixture.intent.pairing = None,
            RequestRole::Basis => fixture.intent.basis = None,
        }
        assert!(
            matches!(fixture.check().outcome(), NextWindowOutcome::Need(NextWindowNeed::MissingOperand(found)) if *found == role)
        );
    }
    // (´alg:wccheck:starting´) Each adjacent missing pair names its earlier role.
    for pair in roles.windows(2) {
        let mut fixture = Fixture::new();
        for role in pair {
            match role {
                RequestRole::Mode => fixture.intent.mode = None,
                RequestRole::Context => fixture.intent.context = None,
                RequestRole::ActorOrCreation => {
                    fixture.intent.mode = Some(WindowMode::ExistingActor {
                        actor: None,
                        starting: &S,
                    })
                }
                RequestRole::Version => fixture.intent.version = None,
                RequestRole::Pairing => fixture.intent.pairing = None,
                RequestRole::Basis => fixture.intent.basis = None,
            }
        }
        assert!(
            matches!(fixture.check().outcome(), NextWindowOutcome::Need(NextWindowNeed::MissingOperand(found)) if *found == pair[0])
        );
    }
    let mut fixture = Fixture::new();
    fixture.intent.mode = Some(WindowMode::Creation {
        association: Some(&ISSUANCE),
    });
    fixture.intent.context = None;
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::MissingOperand(RequestRole::Context))
    ));
    fixture.intent.context = Some(&CONTEXT);
    fixture.intent.version = Some(FamilyVersion {
        major: 1,
        minor: 0,
        patch: 0,
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::InvalidMode)
    ));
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
        FamilyVersion {
            major: 0,
            minor: 0,
            patch: 1,
        },
    ] {
        let mut fixture = Fixture::new();
        fixture.intent.version = Some(version);
        fixture.basis = WindowBasisView::Missing(StartingRole::Projection);
        assert!(matches!(
            fixture.check().outcome(),
            NextWindowOutcome::Refused(NextWindowRefused::BadVersionOrPairing)
        ));
    }
    let mut fixture = Fixture::new();
    fixture.intent.pairing = Some(InterpretationPairing::Other);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::BadVersionOrPairing)
    ));
}

#[test]
/// ´test:unit:starting-metadata-and-dependencies´
fn starting_metadata_and_dependencies() {
    let mut fixture = Fixture::new();
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.context = None;
        view.subject = Some(&REQUEST_SUBJECT);
        view.recognized = false;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Context))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.context = Some(&OTHER_CONTEXT);
        view.recognized = false;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::StartingBasis
        ))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.context = Some(&CONTEXT);
        view.recognized = false;
        view.complete = false;
    }
    // (´alg:wccheck:dependencies´) Recognition precedes coverage in row 8.
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Recognition))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.recognized = true;
        view.complete = false;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Coverage))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.complete = true;
        view.counted = None;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::CountedWindow))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.counted = Some(CountedSets::Counted {
            subject: None,
            sets: None,
        });
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::CountedSubject))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: None,
        });
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Sets))
    ));
    let mut fixture = Fixture::new();
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.subject = None;
        view.actor = Some(NativeAsset::from_bytes(word(2)));
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Subject))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.subject = Some(&REQUEST_SUBJECT);
        view.actor = None;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::StartingBasis(StartingRole::Actor))
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.actor = Some(NativeAsset::from_bytes(word(2)));
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::StartingBasis
        ))
    ));
}

#[test]
/// ´test:unit:starting-subject-and-set-order´
fn starting_subject_and_set_order() {
    let mut fixture = Fixture::new();
    static WRONG_REQUEST: BasisSubject<'static, Native> = BasisSubject::Creation {
        association: &ISSUANCE,
        path: &PATH,
        anchor: &ANCHOR,
    };
    fixture.intent.basis = Some(&WRONG_REQUEST);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::Request
        ))
    ));
    let mut fixture = Fixture::new();
    static WRONG_COUNTED: BasisSubject<'static, Native> = BasisSubject::Existing {
        scope: &SCOPE,
        movement: &MOVEMENT,
        path: &PATH,
        anchor: WindowAnchor::Counted(&OTHER_OPEN),
    };
    fixture.intent.basis = Some(&WRONG_COUNTED);
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.subject = Some(&WRONG_COUNTED);
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: Some(&SETS_CONFLICT),
        });
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::CountedWindow
        ))
    ));
    fixture.intent.basis = Some(&REQUEST_SUBJECT);
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.subject = Some(&REQUEST_SUBJECT);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSetAssociation {
            first: 0,
            second: 1
        })
    ));
    fixture.intent.mode = Some(WindowMode::ExistingActor {
        actor: Some(NativeAsset::from_bytes(word(1))),
        starting: &P,
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSetAssociation {
            first: 0,
            second: 1
        })
    ));
    fixture.intent.mode = Some(WindowMode::ExistingActor {
        actor: Some(NativeAsset::from_bytes(word(1))),
        starting: &S,
    });
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: Some(&SETS_WORD_CONFLICT),
        });
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSetAssociation {
            first: 0,
            second: 1
        })
    ));
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: Some(&SETS_EQUAL),
        });
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::PlanConsistent(_)
    ));
    fixture.intent.mode = Some(WindowMode::ExistingActor {
        actor: Some(NativeAsset::from_bytes(word(1))),
        starting: &P,
    });
    fixture.intent.expression = TargetExpression::Changes {
        add: &DROP,
        drop: &DROP,
    };
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::StartingSetMismatch)
    ));
}

#[test]
/// ´test:unit:target-forms-and-no-ops´
fn target_forms_and_no_ops() {
    let mut fixture = Fixture::new();
    static TARGET: [Word; 2] = [word(5), word(6)];
    fixture.intent.expression = TargetExpression::Complete(&TARGET);
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target() == TARGET)
    );
    fixture.intent.expression = TargetExpression::CompleteAndChanges {
        target: &TARGET,
        add: &ADD,
        drop: &DROP,
    };
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target() == TARGET)
    );
    fixture.intent.expression = TargetExpression::CompleteAndChanges {
        target: &S,
        add: &ADD,
        drop: &DROP,
    };
    fixture.pending = PendingWindowView::Missing(PendingRole::Projection);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::TargetMismatch)
    ));
    fixture.pending = Fixture::new().pending;
    static NOOP_ADD: [Word; 1] = [word(5)];
    static NOOP_DROP: [Word; 1] = [word(9)];
    fixture.intent.expression = TargetExpression::Changes {
        add: &NOOP_ADD,
        drop: &NOOP_DROP,
    };
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target() == S)
    );
    static REPEATED: [Word; 4] = [word(6), word(5), word(6), word(5)];
    fixture.intent.expression = TargetExpression::Complete(&REPEATED);
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target() == TARGET)
    );
    fixture.intent.expression = TargetExpression::Complete(&[]);
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.closed = Some(&[]);
        view.open = Some(&CREATION_OPEN);
    }
    // The creation open entry is linked to the counted anchor and contains the present empty set.
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.target().is_empty() && plan.remaining().is_empty())
    );
}

#[test]
/// ´test:unit:creation-and-no-counted-window´
fn creation_and_no_counted_window() {
    let mut fixture = Fixture::new();
    fixture.intent.mode = Some(WindowMode::Creation {
        association: Some(&ISSUANCE),
    });
    fixture.intent.basis = Some(&REQUEST_CREATION_SUBJECT);
    fixture.intent.expression = TargetExpression::Complete(&[]);
    fixture.basis = WindowBasisView::Creation(CreationWindowBasis {
        context: Some(&CONTEXT),
        subject: Some(&REQUEST_CREATION_SUBJECT),
        association: Some(&ISSUANCE),
        complete: true,
    });
    fixture.pending = PendingWindowView::Supplied(PendingWindows {
        context: Some(&CONTEXT),
        actor: Some(ActorSubject::Creation(&ISSUANCE)),
        basis: Some(&REQUEST_CREATION_SUBJECT),
        complete: true,
        closed: Some(&[]),
        open: Some(&CREATION_OPEN),
        effects: Some(&EFFECTS),
    });
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.starting().is_none() && plan.target().is_empty())
    );
    fixture.intent.mode = Some(WindowMode::Creation {
        association: Some(&OTHER_ISSUANCE),
    });
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::Request
        ))
    ));
    let mut fixture = Fixture::new();
    static INITIAL_REQUEST: BasisSubject<'static, Native> = BasisSubject::Existing {
        scope: &SCOPE,
        movement: &MOVEMENT,
        path: &PATH,
        anchor: WindowAnchor::Initial(&ANCHOR),
    };
    fixture.intent.basis = Some(&INITIAL_REQUEST);
    fixture.intent.mode = Some(WindowMode::ExistingActor {
        actor: Some(NativeAsset::from_bytes(word(1))),
        starting: &[],
    });
    fixture.intent.expression = TargetExpression::Complete(&[]);
    fixture.basis = WindowBasisView::Existing(ExistingWindowBasis {
        context: Some(&CONTEXT),
        subject: Some(&INITIAL_REQUEST),
        actor: Some(NativeAsset::from_bytes(word(1))),
        recognized: true,
        complete: true,
        counted: Some(CountedSets::KnownNoCountedWindow),
    });
    fixture.pending = PendingWindowView::Supplied(PendingWindows {
        context: Some(&CONTEXT),
        actor: Some(ActorSubject::Existing(NativeAsset::from_bytes(word(1)))),
        basis: Some(&INITIAL_REQUEST),
        complete: true,
        closed: Some(&[]),
        open: Some(&CREATION_OPEN),
        effects: Some(&EFFECTS),
    });
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::PlanConsistent(plan) if plan.starting() == Some(&[][..]))
    );
    fixture.intent.basis = Some(&REQUEST_SUBJECT);
    if let WindowBasisView::Existing(view) = &mut fixture.basis {
        view.subject = Some(&REQUEST_SUBJECT);
    }
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.basis = Some(&REQUEST_SUBJECT);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::CountedWindow
        ))
    ));
}

#[test]
/// ´test:unit:pending-fields-links-and-effects´
fn pending_fields_links_and_effects() {
    let mut fixture = Fixture::new();
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.complete = false;
        view.context = Some(&OTHER_CONTEXT);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::PendingBasis(PendingRole::Coverage))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.complete = true;
        view.context = None;
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::PendingBasis(PendingRole::Context))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.context = Some(&CONTEXT);
        view.open = Some(&BAD_LINK_ENTRY);
        view.effects = Some(&UNRESOLVED);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::Open
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.closed = Some(&REPEATED_CLOSED);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::Closed(1)
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.closed = Some(&CLOSED);
        view.open = Some(&OPEN_ENTRY);
    }
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::Need(NextWindowNeed::UnresolvedEffect(subject)) if core::ptr::eq(*subject, &OTHER_OPEN))
    );
    fixture.intent.selection = WindowSelection::LaterWindow(&OTHER_OPEN);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::UnresolvedEffect(_))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.effects = Some(&EFFECTS);
        view.open = Some(&WRONG_OPEN_ENTRY);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::LaterWindowRealization)
    ));
    fixture.intent.selection = WindowSelection::SelectedOpen(&OPEN);
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.open = Some(&WRONG_OPEN_ENTRY);
    }
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::Refused(NextWindowRefused::IncompatibleOpenWords(value)) if *value == word(9))
    );
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.open = Some(&TWO_UNWANTED_OPEN);
    }
    // (´alg:wccheck:pending´) The first supplied unwanted word is 10, but 9 is least.
    assert!(
        matches!(fixture.check().outcome(), NextWindowOutcome::Refused(NextWindowRefused::IncompatibleOpenWords(value)) if *value == word(9))
    );
}

#[test]
/// ´test:unit:missing-row-before-anchor-conflict´
fn missing_row_before_anchor_conflict() {
    static WRONG_COUNTED: BasisSubject<'static, Native> = BasisSubject::Existing {
        scope: &SCOPE,
        movement: &MOVEMENT,
        path: &PATH,
        anchor: WindowAnchor::Counted(&OTHER_OPEN),
    };
    for (sets, expected) in [
        (&MISSING_ASSOC_SET[..], StartingRole::SetAssociation(0)),
        (&MISSING_WORDS_SET[..], StartingRole::SetWords(0)),
    ] {
        let mut fixture = Fixture::new();
        fixture.intent.basis = Some(&WRONG_COUNTED);
        if let WindowBasisView::Existing(view) = &mut fixture.basis {
            view.subject = Some(&WRONG_COUNTED);
            view.counted = Some(CountedSets::Counted {
                subject: Some(&ANCHOR),
                sets: Some(sets),
            });
        }
        assert!(
            matches!(fixture.check().outcome(), NextWindowOutcome::Need(NextWindowNeed::StartingBasis(found)) if *found == expected)
        );
    }
}

#[test]
/// ´test:unit:pending-presence-and-subject-order´
fn pending_presence_and_subject_order() {
    let mut fixture = Fixture::new();
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.context = Some(&OTHER_CONTEXT);
        view.closed = Some(&MISSING_CLOSED_SUBJECT);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::PendingBasis(PendingRole::ClosedSubject(0)))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.closed = Some(&MISSING_CLOSED_WORDS);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Need(NextWindowNeed::PendingBasis(PendingRole::ClosedWords(0)))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.closed = Some(&CLOSED);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.context = Some(&CONTEXT);
        view.actor = Some(ActorSubject::Existing(NativeAsset::from_bytes(word(2))));
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.actor = Some(ActorSubject::Existing(NativeAsset::from_bytes(word(1))));
        view.basis = Some(&BAD_SCOPE_SUBJECT);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.basis = Some(&REQUEST_SUBJECT);
        view.open = Some(&REPEATED_ANCHOR_OPEN);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::Open
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.open = Some(&REPEATED_CLOSED_OPEN);
    }
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::Open
        ))
    ));
    if let PendingWindowView::Supplied(view) = &mut fixture.pending {
        view.open = Some(&OPEN_ENTRY);
    }
    fixture.intent.selection = WindowSelection::SelectedOpen(&OTHER_OPEN);
    assert!(matches!(
        fixture.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::Open
        ))
    ));

    // (´alg:wccheck:pending´) Both disagreements have the same public reason.
    // Two context equalities mean the bad pending context was compared after the
    // starting context and stopped the row before the bad pending actor.
    let mut context_and_actor = Fixture::new();
    if let PendingWindowView::Supplied(view) = &mut context_and_actor.pending {
        view.context = Some(&OTHER_CONTEXT);
        view.actor = Some(ActorSubject::Existing(NativeAsset::from_bytes(word(2))));
    }
    CONTEXT_EQUALITIES.with(|count| count.set(0));
    BASIS_EQUALITIES.with(|count| count.set(0));
    assert!(matches!(
        context_and_actor.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
    assert_eq!(CONTEXT_EQUALITIES.with(Cell::get), 2);
    // One basis equality belongs to the starting check; pending basis was skipped.
    assert_eq!(BASIS_EQUALITIES.with(Cell::get), 1);

    // Two context equalities and one basis equality mean the bad pending actor
    // was checked after context and before the bad pending basis.
    let mut actor_and_basis = Fixture::new();
    if let PendingWindowView::Supplied(view) = &mut actor_and_basis.pending {
        view.actor = Some(ActorSubject::Existing(NativeAsset::from_bytes(word(2))));
        view.basis = Some(&BAD_SCOPE_SUBJECT);
    }
    CONTEXT_EQUALITIES.with(|count| count.set(0));
    BASIS_EQUALITIES.with(|count| count.set(0));
    assert!(matches!(
        actor_and_basis.check().outcome(),
        NextWindowOutcome::Refused(NextWindowRefused::ConflictingPendingSubject(
            WindowLocation::PendingBasis
        ))
    ));
    assert_eq!(CONTEXT_EQUALITIES.with(Cell::get), 2);
    assert_eq!(BASIS_EQUALITIES.with(Cell::get), 1);
}

#[test]
/// ´test:unit:shuffled-sets-preserve-plan´
fn shuffled_sets_preserve_plan() {
    let mut first = Fixture::new();
    first.intent.mode = Some(WindowMode::ExistingActor {
        actor: Some(NativeAsset::from_bytes(word(1))),
        starting: &REVERSED_S,
    });
    if let WindowBasisView::Existing(view) = &mut first.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: Some(&SETS_SHUFFLED),
        });
    }
    let mut second = Fixture::new();
    if let WindowBasisView::Existing(view) = &mut second.basis {
        view.counted = Some(CountedSets::Counted {
            subject: Some(&ANCHOR),
            sets: Some(&SETS_ORDERED),
        });
    }
    let a = first.check();
    let b = second.check();
    let (NextWindowOutcome::PlanConsistent(a), NextWindowOutcome::PlanConsistent(b)) =
        (a.outcome(), b.outcome())
    else {
        panic!("expected plans");
    };
    assert_eq!(a.starting(), b.starting());
    assert_eq!(a.target(), b.target());
    assert_eq!(a.remaining(), b.remaining());
    assert!(core::ptr::eq(
        a.closed()[0].subject(),
        b.closed()[0].subject()
    ));
    assert!(core::ptr::eq(
        a.closed()[1].preceding(),
        b.closed()[1].preceding()
    ));
    assert!(core::ptr::eq(a.intent(), &first.intent));
    assert!(core::ptr::eq(b.intent(), &second.intent));
}
