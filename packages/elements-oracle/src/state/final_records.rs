//! Normalize supplied final records before private framing (´def:fnormguide:scope´).

use crate::records::{self, FrameError, FrameRefused, FrameUnable, Key, RecordRef};
use crate::storage::{reserve, reserve_exact};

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
    pub included_totals: &'a [RecordRef<'a>],
    pub catalogue: &'a [RecordRef<'a>],
    pub publications: &'a [FinalPublication<'a>],
}

/// The supplied change, catalogue row or publication an answer names (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordLocation {
    Change(usize),
    IncludedTotal(usize),
    Catalogue(usize),
    Publication(usize),
}

/// A supplied inconsistency, not an invalid chain (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsRefused {
    WrongRole,
    KeyMismatch,
    DuplicateKey,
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

/// A semantic recipe length that cannot be encoded (´judg:fnormvalues:answers´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinalRecordsUnable {
    Length,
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
    outcome: FinalRecordsOutcome,
}

impl<'a, B> FinalRecordsAnswer<'a, B> {
    pub fn basis(&self) -> &'a B {
        self.basis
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
fn answer<'a, B>(basis: &'a B, outcome: FinalRecordsOutcome) -> FinalRecordsAnswer<'a, B> {
    let answer = FinalRecordsAnswer { basis, outcome };
    assert_basis_ground(&answer, basis);
    answer
}
fn frame_error(error: FrameError, location: FinalRecordLocation) -> FinalRecordsOutcome {
    match error {
        FrameError::Unable(FrameUnable::Length) => {
            FinalRecordsOutcome::Unable(FinalRecordsUnable::Length)
        }
        FrameError::Refused(reason) => {
            let reason = match reason {
                FrameRefused::Continuity => FinalRecordsRefused::Continuity,
                FrameRefused::GapPresence => FinalRecordsRefused::GapPresence,
                FrameRefused::WindowOrder => FinalRecordsRefused::WindowOrder,
                FrameRefused::NameWidth => FinalRecordsRefused::NameWidth,
                FrameRefused::PublicationPredecessor => FinalRecordsRefused::PublicationPredecessor,
                // (´inv:oraclestore:same-records´) The stream order is checked before framing.
                FrameRefused::RecordOrder => {
                    unreachable!("canonical stream order was checked before framing")
                }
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

#[derive(Clone, Eq, PartialEq)]
struct CanonicalKey {
    kind: u8,
    bytes: [u8; 64],
    len: usize,
}
impl CanonicalKey {
    fn from_key(key: Key) -> Self {
        Self {
            kind: key.kind,
            bytes: key.bytes,
            len: key.len,
        }
    }
    fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}
impl PartialOrd for CanonicalKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for CanonicalKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.kind, self.as_bytes()).cmp(&(other.kind, other.as_bytes()))
    }
}
fn record_key(
    record: RecordRef<'_>,
    location: FinalRecordLocation,
) -> Result<CanonicalKey, FinalRecordsOutcome> {
    records::key(record)
        .map(CanonicalKey::from_key)
        .map_err(|error| frame_error(error, location))
}
fn inspect(
    record: RecordRef<'_>,
    location: FinalRecordLocation,
) -> Result<CanonicalKey, FinalRecordsOutcome> {
    records::validate(record).map_err(|error| frame_error(error, location))?;
    record_key(record, location)
}
fn same_value(final_value: RecordRef<'_>, prior: RecordRef<'_>) -> bool {
    match (final_value, prior) {
        (RecordRef::Gross { total: a, .. }, RecordRef::Gross { total: b, .. }) => {
            a.as_bytes() == b.as_bytes()
        }
        (RecordRef::Token { value: a, .. }, RecordRef::Token { value: b, .. }) => a == b,
        (RecordRef::Gap { value: a, .. }, RecordRef::Gap { value: b, .. }) => a == b,
        _ => false,
    }
}
type Batch<T> = Vec<(CanonicalKey, usize, T)>;
type Selected<'a> = Vec<(CanonicalKey, RecordRef<'a>)>;

fn finish_batch<T>(
    batch: &mut Batch<T>,
    local_failure: Option<(usize, FinalRecordsOutcome)>,
    location: impl Fn(usize) -> FinalRecordLocation,
) -> Result<(), FinalRecordsOutcome> {
    // (´alg:fnormcheck:input´) A local error at a position follows an earlier duplicate.
    batch.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let duplicate = batch
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1].1)
        .min();
    if let Some(position) = duplicate
        && local_failure
            .as_ref()
            .is_none_or(|(failed, _)| position < *failed)
    {
        return Err(refused(
            location(position),
            FinalRecordsRefused::DuplicateKey,
        ));
    }
    if let Some((_, failure)) = local_failure {
        return Err(failure);
    }
    Ok(())
}

fn selected_append<'a>(
    selected: &mut Selected<'a>,
    record: RecordRef<'a>,
    location: FinalRecordLocation,
) -> Result<(), FinalRecordsOutcome> {
    let key = record_key(record, location)?;
    // (´conv:fnormcheck:account´) Incidence is not known before association closure.
    reserve(selected, 1);
    selected.push((key, record));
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
    catalogue: &Batch<RecordRef<'a>>,
    selected: &mut Selected<'a>,
) -> Result<(), FinalRecordsOutcome> {
    let probe = RecordRef::KeySet {
        name,
        established_length: 0,
    };
    let key = record_key(probe, location)?;
    let record = catalogue
        .binary_search_by(|probe| probe.0.cmp(&key))
        .ok()
        .map(|index| catalogue[index].2)
        .ok_or_else(|| need(location, FinalRecordsNeed::MissingKeySet(*name)))?;
    selected_append(selected, record, location)
}
fn require_window<'a>(
    identity: &[u8; 32],
    location: FinalRecordLocation,
    catalogue: &Batch<RecordRef<'a>>,
    selected: &mut Selected<'a>,
) -> Result<(), FinalRecordsOutcome> {
    let probe = RecordRef::Window {
        identity,
        names: &[],
    };
    let key = record_key(probe, location)?;
    let record = catalogue
        .binary_search_by(|probe| probe.0.cmp(&key))
        .ok()
        .map(|index| catalogue[index].2)
        .ok_or_else(|| need(location, FinalRecordsNeed::MissingWindow(*identity)))?;
    selected_append(selected, record, location)?;
    if let RecordRef::Window { names, .. } = record {
        for name in names {
            require_key_set(name, location, catalogue, selected)?;
        }
    }
    Ok(())
}

fn run<'a, B>(
    request: &FinalRecordsRequest<'a, B>,
    destination: &mut Vec<u8>,
) -> FinalRecordsOutcome {
    let mut inner = || -> Result<records::FrameResult, FinalRecordsOutcome> {
        let mut changes = Vec::new();
        reserve_exact(&mut changes, request.changes.len());
        // Validate changes, included totals, catalogue, then publications (´alg:fnormcheck:input´).
        let mut failure = None;
        for (index, supplied) in request.changes.iter().enumerate() {
            let location = FinalRecordLocation::Change(index);
            let change = *supplied;
            if !matches!(
                change.final_value,
                RecordRef::Gross { .. } | RecordRef::Token { .. } | RecordRef::Gap { .. }
            ) {
                failure = Some((index, refused(location, FinalRecordsRefused::WrongRole)));
                break;
            }
            let key = match inspect(change.final_value, location) {
                Ok(key) => key,
                Err(error) => {
                    failure = Some((index, error));
                    break;
                }
            };
            if let PriorRecord::Present(prior) = change.predecessor {
                let prior_key = match inspect(prior, location) {
                    Ok(key) => key,
                    Err(error) => {
                        failure = Some((index, error));
                        break;
                    }
                };
                if key != prior_key {
                    failure = Some((index, refused(location, FinalRecordsRefused::KeyMismatch)));
                    break;
                }
            }
            changes.push((key, index, (change, false)));
        }
        finish_batch(&mut changes, failure, FinalRecordLocation::Change)?;

        let mut included_totals = Vec::new();
        reserve_exact(&mut included_totals, request.included_totals.len());
        let mut failure = None;
        for (index, record) in request.included_totals.iter().copied().enumerate() {
            let location = FinalRecordLocation::IncludedTotal(index);
            if !matches!(record, RecordRef::IncludedTotal { .. }) {
                failure = Some((index, refused(location, FinalRecordsRefused::WrongRole)));
                break;
            }
            match inspect(record, location) {
                Ok(key) => included_totals.push((key, index, record)),
                Err(error) => {
                    failure = Some((index, error));
                    break;
                }
            }
        }
        finish_batch(
            &mut included_totals,
            failure,
            FinalRecordLocation::IncludedTotal,
        )?;

        let mut catalogue = Vec::new();
        reserve_exact(&mut catalogue, request.catalogue.len());
        let mut failure = None;
        for (index, supplied) in request.catalogue.iter().enumerate() {
            let location = FinalRecordLocation::Catalogue(index);
            let record = *supplied;
            if !matches!(record, RecordRef::Window { .. } | RecordRef::KeySet { .. }) {
                failure = Some((index, refused(location, FinalRecordsRefused::WrongRole)));
                break;
            }
            match inspect(record, location) {
                Ok(key) => catalogue.push((key, index, record)),
                Err(error) => {
                    failure = Some((index, error));
                    break;
                }
            }
        }
        finish_batch(&mut catalogue, failure, FinalRecordLocation::Catalogue)?;

        let mut publications = Vec::new();
        reserve_exact(&mut publications, request.publications.len());
        let mut failure = None;
        for (index, supplied) in request.publications.iter().enumerate() {
            let location = FinalRecordLocation::Publication(index);
            let publication = *supplied;
            if !matches!(publication.record, RecordRef::Publication { .. }) {
                failure = Some((index, refused(location, FinalRecordsRefused::WrongRole)));
                break;
            }
            match inspect(publication.record, location) {
                Ok(key) => publications.push((key, index, publication)),
                Err(error) => {
                    failure = Some((index, error));
                    break;
                }
            }
        }
        finish_batch(&mut publications, failure, FinalRecordLocation::Publication)?;

        // Missing precedes omission and association closure (´alg:fnormcheck:delta´).
        for (_, index, (change, changed)) in &mut changes {
            let location = FinalRecordLocation::Change(*index);
            *changed = match change.predecessor {
                PriorRecord::Missing => {
                    return Err(need(location, FinalRecordsNeed::MissingPredecessor));
                }
                PriorRecord::Absent => {
                    !matches!(change.final_value, RecordRef::Gap { value: None, .. })
                }
                PriorRecord::Present(prior) => !same_value(change.final_value, prior),
            };
        }
        let mut selected = Vec::new();
        for (_, index, (change, changed)) in &changes {
            if !changed {
                continue;
            }
            let location = FinalRecordLocation::Change(*index);
            selected_append(&mut selected, change.final_value, location)?;
            match change.final_value {
                RecordRef::Token { value, .. } => {
                    require_window(&value.current.window, location, &catalogue, &mut selected)?
                }
                RecordRef::Gap {
                    value: Some(value), ..
                } => require_window(&value.attached.window, location, &catalogue, &mut selected)?,
                _ => {}
            }
        }
        // (´alg:fnormcheck:delta´) Inclusion is a movement fact, even without a Gross change.
        for (_, index, record) in &included_totals {
            selected_append(
                &mut selected,
                *record,
                FinalRecordLocation::IncludedTotal(*index),
            )?;
        }
        // (´alg:fnormcheck:associations´) Canonical publication keys encode
        // numeric positions in big-endian order, so this index is position-ordered.
        for (_, index, publication) in &publications {
            let location = FinalRecordLocation::Publication(*index);
            selected_append(&mut selected, publication.record, location)?;
            for identity in publication.required_windows {
                require_window(identity, location, &catalogue, &mut selected)?;
            }
            for name in publication.required_key_sets {
                require_key_set(name, location, &catalogue, &mut selected)?;
            }
        }
        // (´alg:fnormcheck:stream´) Group the complete reference batch once.
        selected.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        selected.dedup_by(|a, b| a.0 == b.0);
        let count = selected.len();
        let mut records = Vec::new();
        // Reserve the complete private list before copying it (´bound:fnormcheck:memory´).
        reserve_exact(&mut records, count);
        records.extend(selected.iter().map(|(_, record)| *record));
        let mut previous = None;
        for (rank, (key, _)) in selected.iter().enumerate() {
            let current = Key {
                kind: key.kind,
                bytes: key.bytes,
                len: key.len,
            };
            assert_stream_step(stream_step(previous, current, rank, count));
            previous = Some(current);
        }
        assert_stream_step(records.len() == count);
        let measured = records::measure(&records)
            .map_err(|error| frame_error(error, FinalRecordLocation::Change(0)))?;
        if destination.len() < measured.bytes {
            let additional = measured.bytes - destination.len();
            // No mutation until the complete extent is reserved (´alg:fnormcheck:stream´).
            reserve_exact(destination, additional);
            destination.resize(measured.bytes, 0);
        }
        records::write(&records, destination)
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
///
/// # Panics
///
/// Panics with "unable to allocate more memory" if the complete output or
/// normalization storage cannot be represented or reserved. The caller cannot
/// arrange a smaller answer by exhausting memory (´req:oborder:allocation´).
pub fn write_final_records<'a, B>(
    request: &FinalRecordsRequest<'a, B>,
    destination: &mut Vec<u8>,
) -> FinalRecordsAnswer<'a, B> {
    answer(request.basis, run(request, destination))
}

#[cfg(test)]
mod tests;
