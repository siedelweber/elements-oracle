//! Borrowed inputs and private plan storage (´schema:wcvalues:request´) (´def:wcvalues:plan´).

use elements_oracle::border::FamilyVersion;
use elements_witness_types::NativeAsset;

use crate::preparation::ConstructionReportTypes;

// Complete subject equality is needed only for windows (´def:wcvalues:native´).
pub trait WindowNativeTypes: ConstructionReportTypes {
    fn same_subject(left: &Self::EvidenceSubject, right: &Self::EvidenceSubject) -> bool;
}

pub struct NextWindowIntent<'a, N: WindowNativeTypes> {
    pub mode: Option<WindowMode<'a, N>>,
    pub context: Option<&'a N::RequestedContext>,
    pub version: Option<FamilyVersion>,
    pub pairing: Option<InterpretationPairing>,
    pub basis: Option<&'a BasisSubject<'a, N>>,
    pub selection: WindowSelection<'a, N>,
    pub expression: TargetExpression<'a>,
}

pub enum WindowMode<'a, N: WindowNativeTypes> {
    ExistingActor {
        actor: Option<NativeAsset>,
        starting: &'a [[u8; 32]],
    },
    Creation {
        association: Option<&'a N::IssuanceIntent>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterpretationPairing {
    KeyDocumentV0,
    Other,
}

pub enum TargetExpression<'a> {
    Complete(&'a [[u8; 32]]),
    Changes {
        add: &'a [[u8; 32]],
        drop: &'a [[u8; 32]],
    },
    CompleteAndChanges {
        target: &'a [[u8; 32]],
        add: &'a [[u8; 32]],
        drop: &'a [[u8; 32]],
    },
}

pub enum WindowSelection<'a, N: WindowNativeTypes> {
    SelectedOpen(&'a N::EvidenceSubject),
    LaterWindow(&'a N::EvidenceSubject),
}

pub enum WindowAnchor<'a, N: WindowNativeTypes> {
    Counted(&'a N::EvidenceSubject),
    Initial(&'a N::EvidenceSubject),
}

pub enum BasisSubject<'a, N: WindowNativeTypes> {
    Existing {
        scope: &'a N::Basis,
        movement: &'a N::EvidenceSubject,
        path: &'a N::EvidenceSubject,
        anchor: WindowAnchor<'a, N>,
    },
    Creation {
        association: &'a N::IssuanceIntent,
        path: &'a N::EvidenceSubject,
        anchor: &'a N::EvidenceSubject,
    },
}

pub enum ActorSubject<'a, N: WindowNativeTypes> {
    Existing(NativeAsset),
    Creation(&'a N::IssuanceIntent),
}

pub enum WindowBasisView<'a, N: WindowNativeTypes> {
    Missing(StartingRole),
    Existing(ExistingWindowBasis<'a, N>),
    Creation(CreationWindowBasis<'a, N>),
}

pub struct ExistingWindowBasis<'a, N: WindowNativeTypes> {
    pub context: Option<&'a N::RequestedContext>,
    pub subject: Option<&'a BasisSubject<'a, N>>,
    pub actor: Option<NativeAsset>,
    pub recognized: bool,
    pub complete: bool,
    pub counted: Option<CountedSets<'a, N>>,
}

pub struct CreationWindowBasis<'a, N: WindowNativeTypes> {
    pub context: Option<&'a N::RequestedContext>,
    pub subject: Option<&'a BasisSubject<'a, N>>,
    pub association: Option<&'a N::IssuanceIntent>,
    pub complete: bool,
}

pub enum CountedSets<'a, N: WindowNativeTypes> {
    KnownNoCountedWindow,
    Counted {
        subject: Option<&'a N::EvidenceSubject>,
        sets: Option<&'a [NamedWindowSet<'a, N>]>,
    },
}

pub struct NamedWindowSet<'a, N: WindowNativeTypes> {
    pub name: &'a [u8; 32],
    pub association: Option<&'a N::EvidenceSubject>,
    pub words: Option<&'a [[u8; 32]]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartingRole {
    Projection,
    Context,
    Subject,
    Actor,
    CreationAssociation,
    Recognition,
    Coverage,
    CountedWindow,
    CountedSubject,
    Sets,
    SetAssociation(usize),
    SetWords(usize),
}

pub enum PendingWindowView<'a, N: WindowNativeTypes> {
    Missing(PendingRole),
    Supplied(PendingWindows<'a, N>),
}

pub struct PendingWindows<'a, N: WindowNativeTypes> {
    pub context: Option<&'a N::RequestedContext>,
    pub actor: Option<ActorSubject<'a, N>>,
    pub basis: Option<&'a BasisSubject<'a, N>>,
    pub complete: bool,
    pub closed: Option<&'a [PendingWindowEntry<'a, N>]>,
    pub open: Option<&'a PendingWindowEntry<'a, N>>,
    pub effects: Option<&'a [WindowEffect<'a, N>]>,
}

pub struct PendingWindowEntry<'a, N: WindowNativeTypes> {
    pub subject: Option<&'a N::EvidenceSubject>,
    pub preceding: Option<&'a N::EvidenceSubject>,
    pub words: Option<&'a [[u8; 32]]>,
}

pub enum WindowEffect<'a, N: WindowNativeTypes> {
    Settled(&'a N::EvidenceSubject),
    Unresolved(&'a N::EvidenceSubject),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PendingRole {
    Projection,
    Coverage,
    Context,
    Actor,
    Basis,
    Closed,
    Open,
    Effects,
    ClosedSubject(usize),
    ClosedPreceding(usize),
    ClosedWords(usize),
    OpenSubject,
    OpenPreceding,
    OpenWords,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowLocation {
    Request,
    StartingBasis,
    CountedWindow,
    PendingBasis,
    Closed(usize),
    Open,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestRole {
    Mode,
    Context,
    ActorOrCreation,
    Version,
    Pairing,
    Basis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NextWindowRefused {
    InvalidMode,
    BadVersionOrPairing,
    ConflictingSubject(WindowLocation),
    ConflictingSetAssociation { first: usize, second: usize },
    StartingSetMismatch,
    AddDropConflict([u8; 32]),
    TargetMismatch,
    ConflictingPendingSubject(WindowLocation),
    IncompatibleOpenWords([u8; 32]),
}

pub enum NextWindowNeed<'a, N: WindowNativeTypes> {
    MissingOperand(RequestRole),
    StartingBasis(StartingRole),
    PendingBasis(PendingRole),
    UnresolvedEffect(&'a N::EvidenceSubject),
    LaterWindowRealization,
}

pub struct ClosedWindowPlan<'a, N: WindowNativeTypes> {
    pub(super) subject: &'a N::EvidenceSubject,
    pub(super) preceding: &'a N::EvidenceSubject,
    pub(super) words: Vec<[u8; 32]>,
}

impl<'a, N: WindowNativeTypes> ClosedWindowPlan<'a, N> {
    pub fn subject(&self) -> &'a N::EvidenceSubject {
        self.subject
    }
    pub fn preceding(&self) -> &'a N::EvidenceSubject {
        self.preceding
    }
    pub fn words(&self) -> &[[u8; 32]] {
        &self.words
    }
}

pub struct NextWindowPlan<'a, N: WindowNativeTypes> {
    pub(super) intent: &'a NextWindowIntent<'a, N>,
    pub(super) basis: &'a WindowBasisView<'a, N>,
    pub(super) pending: &'a PendingWindowView<'a, N>,
    pub(super) starting: Option<Vec<[u8; 32]>>,
    pub(super) target: Vec<[u8; 32]>,
    pub(super) remaining: Vec<[u8; 32]>,
    pub(super) open: Vec<[u8; 32]>,
    pub(super) closed: Vec<ClosedWindowPlan<'a, N>>,
}

impl<'a, N: WindowNativeTypes> NextWindowPlan<'a, N> {
    pub fn intent(&self) -> &'a NextWindowIntent<'a, N> {
        self.intent
    }
    pub fn basis(&self) -> &'a WindowBasisView<'a, N> {
        self.basis
    }
    pub fn pending(&self) -> &'a PendingWindowView<'a, N> {
        self.pending
    }
    pub fn starting(&self) -> Option<&[[u8; 32]]> {
        self.starting.as_deref()
    }
    pub fn target(&self) -> &[[u8; 32]] {
        &self.target
    }
    pub fn remaining(&self) -> &[[u8; 32]] {
        &self.remaining
    }
    pub fn open(&self) -> &[[u8; 32]] {
        &self.open
    }
    pub fn closed(&self) -> &[ClosedWindowPlan<'a, N>] {
        &self.closed
    }
}

pub enum NextWindowOutcome<'s, 'a, N: WindowNativeTypes> {
    PlanConsistent(&'s NextWindowPlan<'a, N>),
    Refused(&'s NextWindowRefused),
    Need(&'s NextWindowNeed<'a, N>),
}

pub(super) enum StoredOutcome<'a, N: WindowNativeTypes> {
    Plan(NextWindowPlan<'a, N>),
    Refused(NextWindowRefused),
    Need(NextWindowNeed<'a, N>),
}

pub struct NextWindowPlanAnswer<'a, N: WindowNativeTypes> {
    pub(super) intent: &'a NextWindowIntent<'a, N>,
    pub(super) basis: &'a WindowBasisView<'a, N>,
    pub(super) pending: &'a PendingWindowView<'a, N>,
    pub(super) outcome: StoredOutcome<'a, N>,
}

impl<'a, N: WindowNativeTypes> NextWindowPlanAnswer<'a, N> {
    pub fn intent(&self) -> &'a NextWindowIntent<'a, N> {
        self.intent
    }
    pub fn basis(&self) -> &'a WindowBasisView<'a, N> {
        self.basis
    }
    pub fn pending(&self) -> &'a PendingWindowView<'a, N> {
        self.pending
    }
    pub fn outcome(&self) -> NextWindowOutcome<'_, 'a, N> {
        match &self.outcome {
            StoredOutcome::Plan(plan) => NextWindowOutcome::PlanConsistent(plan),
            StoredOutcome::Refused(reason) => NextWindowOutcome::Refused(reason),
            StoredOutcome::Need(reason) => NextWindowOutcome::Need(reason),
        }
    }
}
