//! Normalize supplied final records before private framing (´def:fnormguide:scope´).

// The comparison counter changes, while every ordered key byte remains fixed
// (´conv:fnormcheck:account´) (´alg:fnormcheck:stream´).
#![expect(clippy::mutable_key_type, reason = "only comparison counts mutate")]

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::mem::size_of;
use std::rc::Rc;

use crate::border::{Dimension, LocalBudget, LocalCeilings, LocalUsage, MeterFault};
use crate::records::{self, FrameError, FrameRefused, FrameUnable, Key, RecordRef};

/// Applicable predecessor meaning for one final overlay key (´schema:fnormvalues:request´).
// Keeping the borrowed RecordRef by value preserves this supplied row shape
// without an allocation (´schema:fnormvalues:request´).
#[expect(
    clippy::large_enum_variant,
    reason = "Present carries a borrowed record value"
)]
#[derive(Clone, Copy)]
pub enum PriorRecord<'a> {
    Present(RecordRef<'a>),
    Absent,
    Missing,
}

/// One final overlay value and its applicable predecessor (´schema:fnormvalues:request´).
#[derive(Clone, Copy)]
pub struct FinalRecordChange<'a> {
    pub predecessor: PriorRecord<'a>,
    pub final_value: RecordRef<'a>,
}

/// A publication and its supplied dependency roots (´schema:fnormvalues:request´).
#[derive(Clone, Copy)]
pub struct FinalPublication<'a> {
    pub record: RecordRef<'a>,
    pub required_windows: &'a [[u8; 32]],
    pub required_key_sets: &'a [[u8; 32]],
}

/// Complete supplied operands for conditional normalization (´schema:fnormvalues:request´).
pub struct FinalRecordsRequest<'a, B> {
    pub basis: &'a B,
    pub changes: &'a [FinalRecordChange<'a>],
    pub catalogue: &'a [RecordRef<'a>],
    pub publications: &'a [FinalPublication<'a>],
}

/// The supplied change, catalogue row or publication an answer names (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordLocation {
    Change(usize),
    Catalogue(usize),
    Publication(usize),
}

/// A supplied inconsistency, not an invalid chain (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsRefused {
    WrongRole,
    KeyMismatch,
    DuplicateKey,
    ZeroGross,
    Continuity,
    GapPresence,
    WindowOrder,
    NameWidth,
    PublicationPredecessor,
}

/// A predecessor or association the request did not supply (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsNeed {
    MissingPredecessor,
    MissingWindow([u8; 32]),
    MissingKeySet([u8; 32]),
}

/// An exhausted or unrepresentable meter, length or capacity (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsUnable {
    Exhausted(Dimension),
    Unrepresentable(Dimension),
    Length,
    OutputCapacity { required: usize },
}

/// Framed from the supplied premises; other outcomes write nothing (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsOutcome {
    Framed {
        count: u64,
        written: usize,
    },
    Refused {
        location: FinalRecordLocation,
        reason: FinalRecordsRefused,
    },
    Need {
        location: FinalRecordLocation,
        reason: FinalRecordsNeed,
    },
    Unable(FinalRecordsUnable),
}

/// A result keeps its supplied basis without admitting it (´sig:fnormvalues:call´).
pub struct FinalRecordsAnswer<'a, B> {
    basis: &'a B,
    usage: LocalUsage,
    outcome: FinalRecordsOutcome,
}

impl<'a, B> FinalRecordsAnswer<'a, B> {
    pub fn basis(&self) -> &'a B {
        self.basis
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    pub const fn outcome(&self) -> FinalRecordsOutcome {
        self.outcome
    }
}

fn same_basis<B>(answer: &FinalRecordsAnswer<'_, B>, basis: &B) -> bool {
    std::ptr::eq(answer.basis, basis)
}

fn assert_basis_ground<B>(answer: &FinalRecordsAnswer<'_, B>, basis: &B) {
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_basis(answer, basis));
}

fn answer<'a, B>(
    basis: &'a B,
    usage: LocalUsage,
    outcome: FinalRecordsOutcome,
) -> FinalRecordsAnswer<'a, B> {
    let answer = FinalRecordsAnswer {
        basis,
        usage,
        outcome,
    };
    assert_basis_ground(&answer, basis);
    answer
}

fn unable(fault: MeterFault) -> FinalRecordsOutcome {
    FinalRecordsOutcome::Unable(match fault {
        MeterFault::Exhausted(dimension) => FinalRecordsUnable::Exhausted(dimension),
        MeterFault::Unrepresentable(dimension) => FinalRecordsUnable::Unrepresentable(dimension),
    })
}

fn frame_unable(error: FrameUnable) -> FinalRecordsOutcome {
    FinalRecordsOutcome::Unable(match error {
        FrameUnable::Meter(MeterFault::Exhausted(dimension)) => {
            FinalRecordsUnable::Exhausted(dimension)
        }
        FrameUnable::Meter(MeterFault::Unrepresentable(dimension)) => {
            FinalRecordsUnable::Unrepresentable(dimension)
        }
        FrameUnable::Length => FinalRecordsUnable::Length,
        FrameUnable::OutputCapacity { required } => FinalRecordsUnable::OutputCapacity { required },
    })
}

fn frame_error(error: FrameError, location: FinalRecordLocation) -> FinalRecordsOutcome {
    match error {
        FrameError::Unable(error) => frame_unable(error),
        FrameError::Refused(reason) => {
            if reason == FrameRefused::RecordOrder {
                // (´inv:oraclestore:same-records´)
                debug_assert!(
                    reason != FrameRefused::RecordOrder,
                    "a canonical stream cannot have out-of-order records"
                );
                unreachable!("canonical stream order was checked before framing");
            }
            let reason = match reason {
                FrameRefused::ZeroGross => FinalRecordsRefused::ZeroGross,
                FrameRefused::Continuity => FinalRecordsRefused::Continuity,
                FrameRefused::GapPresence => FinalRecordsRefused::GapPresence,
                FrameRefused::WindowOrder => FinalRecordsRefused::WindowOrder,
                FrameRefused::NameWidth => FinalRecordsRefused::NameWidth,
                FrameRefused::PublicationPredecessor => FinalRecordsRefused::PublicationPredecessor,
                FrameRefused::RecordOrder => unreachable!(),
            };
            FinalRecordsOutcome::Refused { location, reason }
        }
    }
}

fn refused(location: FinalRecordLocation, reason: FinalRecordsRefused) -> FinalRecordsOutcome {
    FinalRecordsOutcome::Refused { location, reason }
}

fn need(location: FinalRecordLocation, reason: FinalRecordsNeed) -> FinalRecordsOutcome {
    FinalRecordsOutcome::Need { location, reason }
}

// Every key uses the records module's sole canonical constructor. The counter
// observes standard BTreeMap comparisons for work reconciliation
// (´alg:fnormcheck:stream´) (´conv:fnormcheck:account´).
#[derive(Clone)]
struct CountedKey {
    key: Key,
    comparisons: Rc<Cell<usize>>,
}

impl PartialEq for CountedKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for CountedKey {}

impl PartialOrd for CountedKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CountedKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.comparisons
            .set(self.comparisons.get().saturating_add(1));
        (self.key.kind, self.key.as_bytes()).cmp(&(other.key.kind, other.key.as_bytes()))
    }
}

fn checked(amount: Option<usize>, dimension: Dimension) -> Result<usize, FinalRecordsOutcome> {
    amount.ok_or_else(|| unable(MeterFault::Unrepresentable(dimension)))
}

// At most eleven entries are compared per B-tree node. An insertion can
// search and split a level, so its allowance covers two node searches and
// pivot comparisons. Charging 8192 bytes
// for each inserted key cumulatively covers node allocations, including
// cascading splits and allocator overhead on this toolchain. The comparison
// allowance covers kind, length and up to 64 key bytes per inspected entry; insertions
// also retain the allowance for two twelve-entry moves per level. This uses
// the same standard-library B-tree assumption as the resident totals index
// (´bound:fnormcheck:memory´) (´cav:rvalues:allocation´).
const NODE_BYTES: usize = 8192;
const KEY_WORK: usize = 66;
const KEY_BUILD_WORK: usize = 144;

fn map_work<V>(len: usize, inserting: bool) -> Result<(usize, usize), FinalRecordsOutcome> {
    let size = checked(len.checked_add(1), Dimension::WorkUnits)?;
    let levels = (usize::BITS - size.leading_zeros()) as usize;
    let per_level = if inserting { 24 } else { 11 };
    let comparisons = checked(
        levels.max(1).checked_mul(per_level * KEY_WORK),
        Dimension::WorkUnits,
    )?;
    let moves = if inserting {
        let entry = checked(
            size_of::<(CountedKey, V)>().checked_add(16),
            Dimension::WorkUnits,
        )?;
        checked(
            levels
                .max(1)
                .checked_mul(24)
                .and_then(|n| n.checked_mul(entry)),
            Dimension::WorkUnits,
        )?
    } else {
        0
    };
    Ok((
        checked(comparisons.checked_add(moves), Dimension::WorkUnits)?,
        moves,
    ))
}

fn lookup<'m, V>(
    map: &'m BTreeMap<CountedKey, V>,
    key: &CountedKey,
    budget: &mut LocalBudget,
) -> Result<Option<&'m V>, FinalRecordsOutcome> {
    let (reserved, moves) = map_work::<V>(map.len(), false)?;
    budget.reserve_work(reserved).map_err(unable)?;
    key.comparisons.set(0);
    let found = map.get(key);
    let actual = checked(
        key.comparisons
            .get()
            .checked_mul(KEY_WORK)
            .and_then(|n| n.checked_add(moves)),
        Dimension::WorkUnits,
    )?;
    budget.reconcile_work(reserved, actual);
    Ok(found)
}

fn insert<V>(
    map: &mut BTreeMap<CountedKey, V>,
    key: CountedKey,
    value: V,
    budget: &mut LocalBudget,
    held: &mut usize,
) -> Result<Option<V>, FinalRecordsOutcome> {
    let (reserved, moves) = map_work::<V>(map.len(), true)?;
    let next = checked(held.checked_add(NODE_BYTES), Dimension::TemporaryBytes)?;
    budget.reserve_temp(NODE_BYTES).map_err(unable)?;
    *held = next;
    budget.reserve_work(reserved).map_err(unable)?;
    key.comparisons.set(0);
    let old = map.insert(key.clone(), value);
    let actual = checked(
        key.comparisons
            .get()
            .checked_mul(KEY_WORK)
            .and_then(|n| n.checked_add(moves)),
        Dimension::WorkUnits,
    )?;
    budget.reconcile_work(reserved, actual);
    Ok(old)
}

fn record_key(
    record: RecordRef<'_>,
    counter: &Rc<Cell<usize>>,
    budget: &mut LocalBudget,
    location: FinalRecordLocation,
) -> Result<CountedKey, FinalRecordsOutcome> {
    budget.reserve_work(KEY_BUILD_WORK).map_err(unable)?;
    let key = records::key(record).map_err(|error| frame_error(error, location))?;
    Ok(CountedKey {
        key,
        comparisons: Rc::clone(counter),
    })
}

fn inspect(
    record: RecordRef<'_>,
    counter: &Rc<Cell<usize>>,
    budget: &mut LocalBudget,
    location: FinalRecordLocation,
) -> Result<CountedKey, FinalRecordsOutcome> {
    budget.reserve_work(1).map_err(unable)?;
    let bytes = records::supplied_size(record).map_err(|error| frame_error(error, location))?;
    budget.input(bytes).map_err(unable)?;
    records::validate(record, budget).map_err(|error| frame_error(error, location))?;
    record_key(record, counter, budget, location)
}

fn same_value(
    final_value: RecordRef<'_>,
    prior: RecordRef<'_>,
    budget: &mut LocalBudget,
) -> Result<bool, FinalRecordsOutcome> {
    budget.reserve_work(2).map_err(unable)?;
    let left = records::supplied_size(final_value)
        .map_err(|error| frame_error(error, FinalRecordLocation::Change(0)))?;
    let right = records::supplied_size(prior)
        .map_err(|error| frame_error(error, FinalRecordLocation::Change(0)))?;
    let work = checked(left.checked_add(right), Dimension::WorkUnits)?;
    budget.reserve_work(work).map_err(unable)?;
    Ok(match (final_value, prior) {
        (RecordRef::Gross { total: a, .. }, RecordRef::Gross { total: b, .. }) => {
            a.as_bytes() == b.as_bytes()
        }
        (RecordRef::Token { value: a, .. }, RecordRef::Token { value: b, .. }) => a == b,
        (RecordRef::Gap { value: a, .. }, RecordRef::Gap { value: b, .. }) => a == b,
        _ => false,
    })
}

fn selected_insert<'a>(
    selected: &mut BTreeMap<CountedKey, RecordRef<'a>>,
    record: RecordRef<'a>,
    counter: &Rc<Cell<usize>>,
    budget: &mut LocalBudget,
    held: &mut usize,
    location: FinalRecordLocation,
) -> Result<(), FinalRecordsOutcome> {
    let key = record_key(record, counter, budget, location)?;
    if lookup(selected, &key, budget)?.is_none() {
        insert(selected, key, record, budget, held)?;
    }
    Ok(())
}

fn stream_step(previous: Option<Key>, current: Key, rank: usize, count: usize) -> bool {
    rank < count
        && previous
            .is_none_or(|last| (last.kind, last.as_bytes()) < (current.kind, current.as_bytes()))
}

fn assert_stream_step(valid: bool) {
    // (´inv:oraclestore:same-records´)
    debug_assert!(valid);
}

fn require_key_set<'a>(
    name: &[u8; 32],
    location: FinalRecordLocation,
    catalogue: &BTreeMap<CountedKey, RecordRef<'a>>,
    selected: &mut BTreeMap<CountedKey, RecordRef<'a>>,
    counter: &Rc<Cell<usize>>,
    budget: &mut LocalBudget,
    held: &mut usize,
) -> Result<(), FinalRecordsOutcome> {
    budget.input(32).map_err(unable)?;
    budget.reserve_work(1).map_err(unable)?;
    let probe = RecordRef::KeySet {
        name,
        established_length: 0,
    };
    let key = record_key(probe, counter, budget, location)?;
    let found = lookup(catalogue, &key, budget)?;
    budget
        .reserve_work(size_of::<RecordRef<'_>>())
        .map_err(unable)?;
    let record = found
        .copied()
        .ok_or_else(|| need(location, FinalRecordsNeed::MissingKeySet(*name)))?;
    selected_insert(selected, record, counter, budget, held, location)
}

fn require_window<'a>(
    identity: &[u8; 32],
    location: FinalRecordLocation,
    catalogue: &BTreeMap<CountedKey, RecordRef<'a>>,
    selected: &mut BTreeMap<CountedKey, RecordRef<'a>>,
    counter: &Rc<Cell<usize>>,
    budget: &mut LocalBudget,
    held: &mut usize,
) -> Result<(), FinalRecordsOutcome> {
    budget.input(32).map_err(unable)?;
    budget.reserve_work(1).map_err(unable)?;
    let probe = RecordRef::Window {
        identity,
        names: &[],
    };
    let key = record_key(probe, counter, budget, location)?;
    let found = lookup(catalogue, &key, budget)?;
    budget
        .reserve_work(size_of::<RecordRef<'_>>())
        .map_err(unable)?;
    let record = found
        .copied()
        .ok_or_else(|| need(location, FinalRecordsNeed::MissingWindow(*identity)))?;
    selected_insert(selected, record, counter, budget, held, location)?;
    if let RecordRef::Window { names, .. } = record {
        for name in names {
            require_key_set(name, location, catalogue, selected, counter, budget, held)?;
        }
    }
    Ok(())
}

fn run<'a, B>(
    request: &FinalRecordsRequest<'a, B>,
    destination: &mut [u8],
    budget: &mut LocalBudget,
    held: &mut usize,
) -> FinalRecordsOutcome {
    let mut inner = || -> Result<records::FrameResult, FinalRecordsOutcome> {
        // The three borrowed-list lengths are supplied input metadata
        // (´conv:fnormcheck:account´).
        budget.input(24).map_err(unable)?;
        // Cover the shared comparison counter and this call's map frame before
        // their storage is used (´bound:fnormcheck:memory´).
        budget.reserve_temp(NODE_BYTES).map_err(unable)?;
        *held = NODE_BYTES;
        let counter = Rc::new(Cell::new(0));
        let mut changes = BTreeMap::new();
        let mut catalogue = BTreeMap::new();
        let mut publications = BTreeMap::new();
        let mut selected = BTreeMap::new();

        // Validate changes, catalogue, then publications before selection
        // (´alg:fnormcheck:input´).
        for (index, supplied) in request.changes.iter().enumerate() {
            let location = FinalRecordLocation::Change(index);
            budget
                .reserve_work(size_of::<FinalRecordChange<'_>>())
                .map_err(unable)?;
            let change = *supplied;
            budget.input(1).map_err(unable)?;
            budget.reserve_work(1).map_err(unable)?;
            if !matches!(
                change.final_value,
                RecordRef::Gross { .. } | RecordRef::Token { .. } | RecordRef::Gap { .. }
            ) {
                return Err(refused(location, FinalRecordsRefused::WrongRole));
            }
            let key = inspect(change.final_value, &counter, budget, location)?;
            budget.input(1).map_err(unable)?;
            budget.reserve_work(1).map_err(unable)?;
            if let PriorRecord::Present(prior) = change.predecessor {
                let prior_key = inspect(prior, &counter, budget, location)?;
                budget.reserve_work(KEY_WORK).map_err(unable)?;
                if key.key.kind != prior_key.key.kind
                    || key.key.as_bytes() != prior_key.key.as_bytes()
                {
                    return Err(refused(location, FinalRecordsRefused::KeyMismatch));
                }
            }
            if insert(&mut changes, key, (index, change), budget, held)?.is_some() {
                return Err(refused(location, FinalRecordsRefused::DuplicateKey));
            }
        }
        for (index, supplied) in request.catalogue.iter().enumerate() {
            let location = FinalRecordLocation::Catalogue(index);
            budget
                .reserve_work(size_of::<RecordRef<'_>>())
                .map_err(unable)?;
            let record = *supplied;
            budget.input(1).map_err(unable)?;
            budget.reserve_work(1).map_err(unable)?;
            if !matches!(record, RecordRef::Window { .. } | RecordRef::KeySet { .. }) {
                return Err(refused(location, FinalRecordsRefused::WrongRole));
            }
            let key = inspect(record, &counter, budget, location)?;
            if insert(&mut catalogue, key, record, budget, held)?.is_some() {
                return Err(refused(location, FinalRecordsRefused::DuplicateKey));
            }
        }
        for (index, supplied) in request.publications.iter().enumerate() {
            let location = FinalRecordLocation::Publication(index);
            budget
                .reserve_work(size_of::<FinalPublication<'_>>())
                .map_err(unable)?;
            let publication = *supplied;
            budget.input(1).map_err(unable)?;
            budget.reserve_work(1).map_err(unable)?;
            if !matches!(publication.record, RecordRef::Publication { .. }) {
                return Err(refused(location, FinalRecordsRefused::WrongRole));
            }
            let key = inspect(publication.record, &counter, budget, location)?;
            // Both dependency-list lengths are supplied, even when empty
            // (´conv:fnormcheck:account´).
            budget.input(16).map_err(unable)?;
            if insert(&mut publications, key, (index, publication), budget, held)?.is_some() {
                return Err(refused(location, FinalRecordsRefused::DuplicateKey));
            }
        }

        // Missing never participates in omission (´alg:fnormcheck:delta´).
        for entry in changes.values() {
            budget
                .reserve_work(size_of::<(usize, FinalRecordChange<'_>)>())
                .map_err(unable)?;
            let (index, change) = *entry;
            let location = FinalRecordLocation::Change(index);
            budget.reserve_work(1).map_err(unable)?;
            let changed = match change.predecessor {
                PriorRecord::Missing => {
                    return Err(need(location, FinalRecordsNeed::MissingPredecessor));
                }
                PriorRecord::Absent => {
                    !matches!(change.final_value, RecordRef::Gap { value: None, .. })
                }
                PriorRecord::Present(prior) => !same_value(change.final_value, prior, budget)?,
            };
            if !changed {
                continue;
            }
            selected_insert(
                &mut selected,
                change.final_value,
                &counter,
                budget,
                held,
                location,
            )?;
        }
        // Complete the delta before asking for any association, so an
        // unobtained predecessor is never hidden by a missing catalogue row
        // (´alg:fnormcheck:delta´) (´alg:fnormcheck:associations´).
        for entry in changes.values() {
            budget
                .reserve_work(size_of::<(usize, FinalRecordChange<'_>)>())
                .map_err(unable)?;
            let (index, change) = *entry;
            let location = FinalRecordLocation::Change(index);
            budget.reserve_work(1).map_err(unable)?;
            let key = record_key(change.final_value, &counter, budget, location)?;
            if lookup(&selected, &key, budget)?.is_none() {
                continue;
            }
            match change.final_value {
                RecordRef::Token { value, .. } => {
                    require_window(
                        &value.current.window,
                        location,
                        &catalogue,
                        &mut selected,
                        &counter,
                        budget,
                        held,
                    )?;
                }
                RecordRef::Gap {
                    value: Some(value), ..
                } => {
                    require_window(
                        &value.attached.window,
                        location,
                        &catalogue,
                        &mut selected,
                        &counter,
                        budget,
                        held,
                    )?;
                }
                _ => {}
            }
        }
        for entry in publications.values() {
            budget
                .reserve_work(size_of::<(usize, FinalPublication<'_>)>())
                .map_err(unable)?;
            let (index, publication) = *entry;
            let location = FinalRecordLocation::Publication(index);
            budget.reserve_work(1).map_err(unable)?;
            selected_insert(
                &mut selected,
                publication.record,
                &counter,
                budget,
                held,
                location,
            )?;
            for identity in publication.required_windows {
                require_window(
                    identity,
                    location,
                    &catalogue,
                    &mut selected,
                    &counter,
                    budget,
                    held,
                )?;
            }
            for name in publication.required_key_sets {
                require_key_set(
                    name,
                    location,
                    &catalogue,
                    &mut selected,
                    &counter,
                    budget,
                    held,
                )?;
            }
        }

        let count = selected.len();
        let copied = checked(
            count.checked_mul(size_of::<RecordRef<'_>>()),
            Dimension::TemporaryBytes,
        )?;
        // An exact-capacity Vec requests copied bytes. Twice that amount plus
        // 8192 covers allocator rounding and metadata on this allocator
        // (´bound:fnormcheck:memory´) (´cav:rvalues:allocation´).
        let list_bytes = checked(
            copied
                .checked_mul(2)
                .and_then(|n| n.checked_add(NODE_BYTES)),
            Dimension::TemporaryBytes,
        )?;
        let next = checked(held.checked_add(list_bytes), Dimension::TemporaryBytes)?;
        budget.reserve_temp(list_bytes).map_err(unable)?;
        *held = next;
        budget.reserve_work(count).map_err(unable)?;
        budget
            .reserve_work(
                count
                    .checked_mul(size_of::<RecordRef<'_>>())
                    .ok_or_else(|| unable(MeterFault::Unrepresentable(Dimension::WorkUnits)))?,
            )
            .map_err(unable)?;
        let mut records = Vec::with_capacity(count);
        records.extend(selected.values().copied());
        let scan_per_key = checked(
            size_of::<Key>().checked_add(KEY_WORK + 1),
            Dimension::WorkUnits,
        )?;
        let scan = checked(count.checked_mul(scan_per_key), Dimension::WorkUnits)?;
        budget.reserve_work(scan).map_err(unable)?;
        let mut previous = None;
        for (rank, key) in selected.keys().enumerate() {
            assert_stream_step(stream_step(previous, key.key, rank, count));
            previous = Some(key.key);
        }
        assert_stream_step(records.len() == count);
        // BTreeMap iteration yields strict kind/key order. The writer's one
        // measurement pays for validation, size and output before mutation
        // (´alg:fnormcheck:stream´) (´conv:fnormcheck:account´).
        records::write(&records, destination, budget)
            .map_err(|error| frame_error(error, FinalRecordLocation::Change(0)))
    };
    match inner() {
        Ok(frame) => FinalRecordsOutcome::Framed {
            count: frame.count,
            written: frame.written,
        },
        Err(outcome) => outcome,
    }
}

/// Normalize supplied values and write one canonical framed stream (´sig:fnormvalues:call´).
pub fn write_final_records<'a, B>(
    request: &FinalRecordsRequest<'a, B>,
    destination: &mut [u8],
    ceilings: LocalCeilings,
) -> FinalRecordsAnswer<'a, B> {
    let mut budget = LocalBudget::new(ceilings);
    let mut held = 0;
    let outcome = run(request, destination, &mut budget, &mut held);
    budget.release_temp(held);
    answer(request.basis, budget.usage(), outcome)
}

#[cfg(test)]
mod tests;
