//! Supplied checks of complete declaration windows (´def:wcguide:scope´).

mod checking;
mod values;

pub use checking::check_next_window;
pub use values::{
    ActorSubject, BasisSubject, ClosedWindowPlan, CountedSets, CreationWindowBasis,
    ExistingWindowBasis, InterpretationPairing, NamedWindowSet, NextWindowIntent, NextWindowNeed,
    NextWindowOutcome, NextWindowPlan, NextWindowPlanAnswer, NextWindowRefused, PendingRole,
    PendingWindowEntry, PendingWindowView, PendingWindows, RequestRole, StartingRole,
    TargetExpression, WindowAnchor, WindowBasisView, WindowEffect, WindowLocation, WindowMode,
    WindowNativeTypes, WindowSelection,
};
