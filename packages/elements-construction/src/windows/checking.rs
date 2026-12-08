//! Ordered supplied-value window check (´rule:wccheck:order´).

use super::values::*;
use crate::storage::reserve_exact;

type Word = [u8; 32];

enum Early<'a, N: WindowNativeTypes> {
    Refused(NextWindowRefused),
    Need(NextWindowNeed<'a, N>),
}

struct StartingValue<'a, N: WindowNativeTypes> {
    set: Option<Vec<Word>>,
    anchor: &'a N::EvidenceSubject,
}

fn missing<'a, N: WindowNativeTypes>(role: RequestRole) -> Early<'a, N> {
    Early::Need(NextWindowNeed::MissingOperand(role))
}

fn starting_need<'a, N: WindowNativeTypes>(role: StartingRole) -> Early<'a, N> {
    Early::Need(NextWindowNeed::StartingBasis(role))
}

fn pending_need<'a, N: WindowNativeTypes>(role: PendingRole) -> Early<'a, N> {
    Early::Need(NextWindowNeed::PendingBasis(role))
}

fn words(source: &[[u8; 32]]) -> Vec<Word> {
    // Reserve the known extent before the Copy writes and in-place grouping (´alg:wcstorage:buffers´).
    let mut result = Vec::new();
    reserve_exact(&mut result, source.len());
    for word in source {
        result.push(*word);
    }
    result.sort_unstable();
    result.dedup();
    result
}

fn total(left: usize, right: usize) -> usize {
    left.checked_add(right)
        .unwrap_or_else(|| panic!("unable to allocate more memory"))
}

fn difference(left: &[Word], right: &[Word]) -> Vec<Word> {
    let mut result = Vec::new();
    reserve_exact(&mut result, left.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() {
        while j < right.len() && right[j] < left[i] {
            j += 1;
        }
        if j == right.len() || right[j] != left[i] {
            result.push(left[i]);
        }
        i += 1;
    }
    result
}

fn union(left: &[Word], right: &[Word]) -> Vec<Word> {
    let mut result = Vec::new();
    reserve_exact(&mut result, total(left.len(), right.len()));
    let (mut i, mut j) = (0, 0);
    while i < left.len() || j < right.len() {
        let next = match (left.get(i), right.get(j)) {
            (Some(a), Some(b)) if a < b => {
                i += 1;
                *a
            }
            (Some(a), Some(b)) if b < a => {
                j += 1;
                *b
            }
            (Some(a), Some(_)) => {
                i += 1;
                j += 1;
                *a
            }
            (Some(a), None) => {
                i += 1;
                *a
            }
            (None, Some(b)) => {
                j += 1;
                *b
            }
            (None, None) => unreachable!("cursor bound"),
        };
        result.push(next);
    }
    result
}

fn same_anchor<N: WindowNativeTypes>(
    left: &WindowAnchor<'_, N>,
    right: &WindowAnchor<'_, N>,
) -> bool {
    match (left, right) {
        (WindowAnchor::Counted(a), WindowAnchor::Counted(b))
        | (WindowAnchor::Initial(a), WindowAnchor::Initial(b)) => N::same_subject(a, b),
        _ => false,
    }
}

fn same_basis<N: WindowNativeTypes>(
    left: &BasisSubject<'_, N>,
    right: &BasisSubject<'_, N>,
) -> bool {
    match (left, right) {
        (
            BasisSubject::Existing {
                scope: a_scope,
                movement: a_movement,
                path: a_path,
                anchor: a_anchor,
            },
            BasisSubject::Existing {
                scope: b_scope,
                movement: b_movement,
                path: b_path,
                anchor: b_anchor,
            },
        ) => {
            N::same_basis(a_scope, b_scope)
                && N::same_subject(a_movement, b_movement)
                && N::same_subject(a_path, b_path)
                && same_anchor(a_anchor, b_anchor)
        }
        (
            BasisSubject::Creation {
                association: a_assoc,
                path: a_path,
                anchor: a_anchor,
            },
            BasisSubject::Creation {
                association: b_assoc,
                path: b_path,
                anchor: b_anchor,
            },
        ) => {
            N::same_issuance(a_assoc, b_assoc)
                && N::same_subject(a_path, b_path)
                && N::same_subject(a_anchor, b_anchor)
        }
        _ => false,
    }
}

fn request_subject_matches<N: WindowNativeTypes>(
    mode: &WindowMode<'_, N>,
    subject: &BasisSubject<'_, N>,
) -> bool {
    match (mode, subject) {
        (WindowMode::ExistingActor { .. }, BasisSubject::Existing { .. }) => true,
        (
            WindowMode::Creation {
                association: Some(a),
            },
            BasisSubject::Creation { association: b, .. },
        ) => N::same_issuance(a, b),
        _ => false,
    }
}

fn starting<'a, N: WindowNativeTypes>(
    intent: &'a NextWindowIntent<'a, N>,
    basis: &'a WindowBasisView<'a, N>,
) -> Result<StartingValue<'a, N>, Early<'a, N>> {
    // Request presence precedes expression and version checks (´alg:wccheck:starting´).
    let mode = intent
        .mode
        .as_ref()
        .ok_or_else(|| missing(RequestRole::Mode))?;
    let context = intent
        .context
        .ok_or_else(|| missing(RequestRole::Context))?;
    match mode {
        WindowMode::ExistingActor { actor, .. } => {
            actor.ok_or_else(|| missing(RequestRole::ActorOrCreation))?;
        }
        WindowMode::Creation { association } => {
            association.ok_or_else(|| missing(RequestRole::ActorOrCreation))?;
        }
    }
    let version = intent
        .version
        .ok_or_else(|| missing(RequestRole::Version))?;
    let pairing = intent
        .pairing
        .ok_or_else(|| missing(RequestRole::Pairing))?;
    let request_subject = intent.basis.ok_or_else(|| missing(RequestRole::Basis))?;
    if matches!(mode, WindowMode::Creation { .. })
        && !matches!(intent.expression, TargetExpression::Complete(_))
    {
        return Err(Early::Refused(NextWindowRefused::InvalidMode));
    }
    if version.major != 0
        || version.minor != 0
        || version.patch != 0
        || pairing != InterpretationPairing::KeyDocumentV0
    {
        return Err(Early::Refused(NextWindowRefused::BadVersionOrPairing));
    }
    match (mode, basis) {
        (_, WindowBasisView::Missing(role)) => Err(starting_need(*role)),
        (
            WindowMode::ExistingActor {
                actor: Some(actor),
                starting: supplied,
            },
            WindowBasisView::Existing(view),
        ) => {
            let projected_context = view
                .context
                .ok_or_else(|| starting_need(StartingRole::Context))?;
            let projected_subject = view
                .subject
                .ok_or_else(|| starting_need(StartingRole::Subject))?;
            let projected_actor = view
                .actor
                .ok_or_else(|| starting_need(StartingRole::Actor))?;
            if !request_subject_matches(mode, request_subject) {
                return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                    WindowLocation::Request,
                )));
            }
            if !N::same_context(context, projected_context)
                || !same_basis(request_subject, projected_subject)
                || *actor != projected_actor
            {
                return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                    WindowLocation::StartingBasis,
                )));
            }
            if !view.recognized {
                return Err(starting_need(StartingRole::Recognition));
            }
            if !view.complete {
                return Err(starting_need(StartingRole::Coverage));
            }
            let counted = view
                .counted
                .as_ref()
                .ok_or_else(|| starting_need(StartingRole::CountedWindow))?;
            let (effective, anchor) = match counted {
                CountedSets::KnownNoCountedWindow => {
                    let BasisSubject::Existing {
                        anchor: WindowAnchor::Initial(anchor),
                        ..
                    } = request_subject
                    else {
                        return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                            WindowLocation::CountedWindow,
                        )));
                    };
                    (Vec::new(), *anchor)
                }
                CountedSets::Counted { subject, sets } => {
                    let subject =
                        subject.ok_or_else(|| starting_need(StartingRole::CountedSubject))?;
                    let sets = sets.ok_or_else(|| starting_need(StartingRole::Sets))?;
                    for (index, row) in sets.iter().enumerate() {
                        row.association
                            .ok_or_else(|| starting_need(StartingRole::SetAssociation(index)))?;
                        row.words
                            .ok_or_else(|| starting_need(StartingRole::SetWords(index)))?;
                    }
                    let BasisSubject::Existing {
                        anchor: WindowAnchor::Counted(anchor),
                        ..
                    } = request_subject
                    else {
                        return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                            WindowLocation::CountedWindow,
                        )));
                    };
                    if !N::same_subject(anchor, subject) {
                        return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                            WindowLocation::CountedWindow,
                        )));
                    }
                    (effective_sets(sets)?, *anchor)
                }
            };
            let supplied = words(supplied);
            if effective != supplied {
                return Err(Early::Refused(NextWindowRefused::StartingSetMismatch));
            }
            Ok(StartingValue {
                set: Some(supplied),
                anchor,
            })
        }
        (
            WindowMode::Creation {
                association: Some(association),
            },
            WindowBasisView::Creation(view),
        ) => {
            let projected_context = view
                .context
                .ok_or_else(|| starting_need(StartingRole::Context))?;
            let projected_subject = view
                .subject
                .ok_or_else(|| starting_need(StartingRole::Subject))?;
            let projected_association = view
                .association
                .ok_or_else(|| starting_need(StartingRole::CreationAssociation))?;
            if !request_subject_matches(mode, request_subject) {
                return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                    WindowLocation::Request,
                )));
            }
            if !N::same_context(context, projected_context)
                || !same_basis(request_subject, projected_subject)
                || !N::same_issuance(association, projected_association)
            {
                return Err(Early::Refused(NextWindowRefused::ConflictingSubject(
                    WindowLocation::StartingBasis,
                )));
            }
            if !view.complete {
                return Err(starting_need(StartingRole::Coverage));
            }
            let BasisSubject::Creation { anchor, .. } = request_subject else {
                unreachable!("checked subject variant")
            };
            Ok(StartingValue {
                set: None,
                anchor: *anchor,
            })
        }
        _ => Err(Early::Refused(NextWindowRefused::ConflictingSubject(
            WindowLocation::StartingBasis,
        ))),
    }
}

fn effective_sets<'a, N: WindowNativeTypes>(
    sets: &'a [NamedWindowSet<'a, N>],
) -> Result<Vec<Word>, Early<'a, N>> {
    // Positions complete the raw-name sort key; all row bodies are normalized privately (´alg:wccheck:sets´).
    let mut rows = Vec::new();
    reserve_exact(&mut rows, sets.len());
    let mut total_words = 0;
    for set in sets {
        let source = set.words.expect("presence checked");
        total_words = total(total_words, source.len());
        rows.push(words(source));
    }
    let mut positions = Vec::new();
    reserve_exact(&mut positions, sets.len());
    for index in 0..sets.len() {
        positions.push(index);
    }
    positions.sort_unstable_by(|a, b| sets[*a].name.cmp(sets[*b].name).then(a.cmp(b)));
    let mut conflict = None;
    for group in positions.chunk_by(|a, b| sets[*a].name == sets[*b].name) {
        let first = group[0];
        for &second in &group[1..] {
            let equal = N::same_subject(
                sets[first].association.expect("presence checked"),
                sets[second].association.expect("presence checked"),
            ) && rows[first] == rows[second];
            if !equal && conflict.is_none_or(|(_, prior)| second < prior) {
                conflict = Some((first, second));
            }
        }
    }
    if let Some((first, second)) = conflict {
        return Err(Early::Refused(
            NextWindowRefused::ConflictingSetAssociation { first, second },
        ));
    }
    let mut effective = Vec::new();
    reserve_exact(&mut effective, total_words);
    for row in &rows {
        for word in row {
            effective.push(*word);
        }
    }
    effective.sort_unstable();
    effective.dedup();
    Ok(effective)
}

fn target<'a, N: WindowNativeTypes>(
    intent: &NextWindowIntent<'a, N>,
    starting: Option<&[Word]>,
) -> Result<Vec<Word>, Early<'a, N>> {
    match intent.expression {
        TargetExpression::Complete(source) => Ok(words(source)),
        TargetExpression::Changes { add, drop }
        | TargetExpression::CompleteAndChanges { add, drop, .. } => {
            let added = words(add);
            let dropped = words(drop);
            let (mut i, mut j) = (0, 0);
            while i < added.len() && j < dropped.len() {
                match added[i].cmp(&dropped[j]) {
                    core::cmp::Ordering::Less => i += 1,
                    core::cmp::Ordering::Greater => j += 1,
                    core::cmp::Ordering::Equal => {
                        return Err(Early::Refused(NextWindowRefused::AddDropConflict(added[i])));
                    }
                }
            }
            let kept = difference(starting.expect("changes require existing mode"), &dropped);
            let computed = union(&kept, &added);
            if let TargetExpression::CompleteAndChanges { target, .. } = intent.expression
                && words(target) != computed
            {
                return Err(Early::Refused(NextWindowRefused::TargetMismatch));
            }
            Ok(computed)
        }
    }
}

fn actor_matches<N: WindowNativeTypes>(
    mode: &WindowMode<'_, N>,
    actor: &ActorSubject<'_, N>,
) -> bool {
    match (mode, actor) {
        (WindowMode::ExistingActor { actor: Some(a), .. }, ActorSubject::Existing(b)) => a == b,
        (
            WindowMode::Creation {
                association: Some(a),
            },
            ActorSubject::Creation(b),
        ) => N::same_issuance(a, b),
        _ => false,
    }
}

fn pending<'a, N: WindowNativeTypes>(
    intent: &'a NextWindowIntent<'a, N>,
    basis: &'a WindowBasisView<'a, N>,
    pending: &'a PendingWindowView<'a, N>,
    starting: Option<Vec<Word>>,
    anchor: &'a N::EvidenceSubject,
    target: Vec<Word>,
) -> Result<NextWindowPlan<'a, N>, Early<'a, N>> {
    let view = match pending {
        PendingWindowView::Missing(role) => return Err(pending_need(*role)),
        PendingWindowView::Supplied(view) => view,
    };
    if !view.complete {
        return Err(pending_need(PendingRole::Coverage));
    }
    let context = view
        .context
        .ok_or_else(|| pending_need(PendingRole::Context))?;
    let actor = view
        .actor
        .as_ref()
        .ok_or_else(|| pending_need(PendingRole::Actor))?;
    let subject = view.basis.ok_or_else(|| pending_need(PendingRole::Basis))?;
    let closed = view
        .closed
        .ok_or_else(|| pending_need(PendingRole::Closed))?;
    let open = view.open.ok_or_else(|| pending_need(PendingRole::Open))?;
    let effects = view
        .effects
        .ok_or_else(|| pending_need(PendingRole::Effects))?;
    for (index, entry) in closed.iter().enumerate() {
        entry
            .subject
            .ok_or_else(|| pending_need(PendingRole::ClosedSubject(index)))?;
        entry
            .preceding
            .ok_or_else(|| pending_need(PendingRole::ClosedPreceding(index)))?;
        entry
            .words
            .ok_or_else(|| pending_need(PendingRole::ClosedWords(index)))?;
    }
    let open_subject = open
        .subject
        .ok_or_else(|| pending_need(PendingRole::OpenSubject))?;
    let open_preceding = open
        .preceding
        .ok_or_else(|| pending_need(PendingRole::OpenPreceding))?;
    let open_words = open
        .words
        .ok_or_else(|| pending_need(PendingRole::OpenWords))?;
    if !N::same_context(intent.context.expect("presence checked"), context)
        || !actor_matches(intent.mode.as_ref().expect("presence checked"), actor)
        || !same_basis(intent.basis.expect("presence checked"), subject)
    {
        return Err(Early::Refused(
            NextWindowRefused::ConflictingPendingSubject(WindowLocation::PendingBasis),
        ));
    }
    let mut previous = anchor;
    for (index, entry) in closed.iter().enumerate() {
        let current = entry.subject.expect("presence checked");
        if !N::same_subject(entry.preceding.expect("presence checked"), previous)
            || N::same_subject(current, anchor)
            || closed[..index]
                .iter()
                .any(|earlier| N::same_subject(current, earlier.subject.expect("presence checked")))
        {
            return Err(Early::Refused(
                NextWindowRefused::ConflictingPendingSubject(WindowLocation::Closed(index)),
            ));
        }
        previous = current;
    }
    if !N::same_subject(open_preceding, previous)
        || N::same_subject(open_subject, anchor)
        || closed.iter().any(|earlier| {
            N::same_subject(open_subject, earlier.subject.expect("presence checked"))
        })
    {
        return Err(Early::Refused(
            NextWindowRefused::ConflictingPendingSubject(WindowLocation::Open),
        ));
    }
    if let WindowSelection::SelectedOpen(selected) = &intent.selection
        && !N::same_subject(selected, open_subject)
    {
        return Err(Early::Refused(
            NextWindowRefused::ConflictingPendingSubject(WindowLocation::Open),
        ));
    }
    for effect in effects {
        if let WindowEffect::Unresolved(subject) = effect {
            return Err(Early::Need(NextWindowNeed::UnresolvedEffect(*subject)));
        }
    }
    if matches!(intent.selection, WindowSelection::LaterWindow(_)) {
        return Err(Early::Need(NextWindowNeed::LaterWindowRealization));
    }
    let open_words = words(open_words);
    for word in &open_words {
        if target.binary_search(word).is_err() {
            return Err(Early::Refused(NextWindowRefused::IncompatibleOpenWords(
                *word,
            )));
        }
    }
    let remaining = difference(&target, &open_words);
    let mut closed_result = Vec::new();
    reserve_exact(&mut closed_result, closed.len());
    for entry in closed {
        closed_result.push(ClosedWindowPlan {
            subject: entry.subject.expect("presence checked"),
            preceding: entry.preceding.expect("presence checked"),
            words: words(entry.words.expect("presence checked")),
        });
    }
    Ok(NextWindowPlan {
        intent,
        basis,
        pending,
        starting,
        target,
        remaining,
        open: open_words,
        closed: closed_result,
    })
}

/// Checks a complete next window against supplied starting and pending views (´sig:wcvalues:call´).
///
/// # Panics
/// Panics with "unable to allocate more memory" if a required reservation fails or its extent
/// cannot be represented, which supplied content can cause (´req:wcstorage:helper´).
/// Internal presence assumptions cannot fail for a caller because their checks precede use
/// (´tab:wccheck:precedence´).
pub fn check_next_window<'a, N: WindowNativeTypes>(
    intent: &'a NextWindowIntent<'a, N>,
    basis: &'a WindowBasisView<'a, N>,
    pending_view: &'a PendingWindowView<'a, N>,
) -> NextWindowPlanAnswer<'a, N> {
    let outcome = match starting(intent, basis).and_then(|starting| {
        let target_set = target(intent, starting.set.as_deref())?;
        pending(
            intent,
            basis,
            pending_view,
            starting.set,
            starting.anchor,
            target_set,
        )
    }) {
        Ok(plan) => StoredOutcome::Plan(plan),
        Err(Early::Refused(reason)) => StoredOutcome::Refused(reason),
        Err(Early::Need(reason)) => StoredOutcome::Need(reason),
    };
    NextWindowPlanAnswer {
        intent,
        basis,
        pending: pending_view,
        outcome,
    }
}

#[cfg(test)]
mod tests;
