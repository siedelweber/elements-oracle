//! Complete supplied-subject preparation (´sig:rvalues:prepare´) (´alg:rvalues:prepare´).

use oracle_reading_types::{
    Act, ActId, ActorName, CommitmentWord, Coordinate, DeclaredWord, KeySetName, OpaqueTarget,
    Operands, PositionInput, TargetCoordinate, TargetTotal, TokenAsset, TokenRow,
};

use crate::amount;
use crate::storage::reserve_exact;

pub(crate) struct SortedIndex<K, V> {
    entries: Vec<(K, V)>,
}

impl<K: Ord, V> SortedIndex<K, V> {
    fn from_entries(entries: Vec<(K, V)>) -> Self {
        Self { entries }
    }

    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        self.entries
            .binary_search_by(|(candidate, _)| candidate.cmp(key))
            .ok()
            .map(|index| &self.entries[index].1)
    }

    pub(crate) fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, value)| value)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &(K, V)> {
        self.entries.iter()
    }
}

impl<K: Ord, V> core::ops::Index<&K> for SortedIndex<K, V> {
    type Output = V;

    fn index(&self, key: &K) -> &Self::Output {
        self.get(key).expect("validated index key")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusedOperand {
    MissingOpening(ActorName),
    ConflictingOpening(ActorName),
    ConflictingAct(ActId),
    MissingWords(ActId),
    ConflictingWords(ActId),
    ConflictingCoordinate(TokenAsset),
    ConflictingTarget(OpaqueTarget),
    ConflictingSet(KeySetName),
    InvalidSetOrder(KeySetName),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnableNeed {
    Position,
    Coordinate(TokenAsset),
    TargetCoordinate(OpaqueTarget),
    NamedSet(KeySetName),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PreparationFault {
    NoReading,
    Refused(RefusedOperand),
    Unable(UnableNeed),
}

pub(crate) struct Prepared<'a, 'b, B> {
    pub(crate) operands: &'b Operands<'a>,
    pub(crate) _position: &'b PositionInput<'a>,
    pub(crate) _basis: &'b B,
    pub(crate) word: CommitmentWord,
    pub(crate) openings: SortedIndex<ActorName, TokenAsset>,
    pub(crate) acts: SortedIndex<ActId, ActorName>,
    pub(crate) new_acts: Vec<Act>,
    pub(crate) totals: SortedIndex<OpaqueTarget, Option<&'a TargetTotal<'a>>>,
    pub(crate) rows: SortedIndex<TokenAsset, Option<&'a TokenRow<'a>>>,
    pub(crate) _sets: SortedIndex<KeySetName, &'a [DeclaredWord]>,
    pub(crate) incidence: SortedIndex<DeclaredWord, Vec<KeySetName>>,
    pub(crate) words: SortedIndex<ActId, Vec<DeclaredWord>>,
    pub(crate) memo: Vec<Vec<((TokenAsset, DeclaredWord), bool)>>,
}

fn normalize<K: Copy + Ord, V: Copy>(
    mut pairs: Vec<(K, usize, V)>,
    same: impl Fn(V, V) -> bool,
) -> (SortedIndex<K, V>, Option<(usize, K)>) {
    // (´alg:rvalues:prepare´) Sort a completed phase by key and source position.
    pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut entries = Vec::new();
    reserve_exact(&mut entries, pairs.len());
    let mut first_conflict = None;
    for (key, position, value) in pairs {
        if let Some((previous_key, previous_value)) = entries.last()
            && *previous_key == key
        {
            if !same(*previous_value, value)
                && first_conflict.is_none_or(|(earlier, _)| position < earlier)
            {
                first_conflict = Some((position, key));
            }
        } else {
            entries.push((key, value));
        }
    }
    (SortedIndex::from_entries(entries), first_conflict)
}

fn failed(reason: RefusedOperand) -> PreparationFault {
    PreparationFault::Refused(reason)
}

fn first_new_acts(a: &[Act], q: &[Act]) -> Vec<Act> {
    let mut old_ids = Vec::new();
    reserve_exact(&mut old_ids, a.len());
    for act in a {
        old_ids.push(act.id);
    }
    old_ids.sort_unstable();
    old_ids.dedup();
    let mut candidates = Vec::new();
    reserve_exact(&mut candidates, q.len());
    for (position, act) in q.iter().enumerate() {
        candidates.push((act.id, position, *act));
    }
    candidates.sort_unstable_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));
    let mut ordered = Vec::new();
    reserve_exact(&mut ordered, q.len());
    let mut previous = None;
    for (id, position, act) in candidates {
        if previous != Some(id) && old_ids.binary_search(&id).is_err() {
            ordered.push((position, act));
        }
        previous = Some(id);
    }
    ordered.sort_unstable_by_key(|(position, _)| *position);
    let mut result = Vec::new();
    reserve_exact(&mut result, ordered.len());
    for (_, act) in ordered {
        result.push(act);
    }
    result
}

fn opening_index(
    operands: &Operands<'_>,
) -> Result<SortedIndex<ActorName, TokenAsset>, PreparationFault> {
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, operands.openings.len());
    for (position, opening) in operands.openings.iter().enumerate() {
        pairs.push((opening.author, position, opening.asset));
    }
    let (index, conflict) = normalize(pairs, |a, b| a == b);
    if let Some((_, author)) = conflict {
        return Err(failed(RefusedOperand::ConflictingOpening(author)));
    }
    Ok(index)
}

fn act_index(operands: &Operands<'_>) -> Result<SortedIndex<ActId, ActorName>, PreparationFault> {
    let length = operands
        .a
        .len()
        .checked_add(operands.q.len())
        .unwrap_or_else(|| panic!("unable to allocate more memory"));
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, length);
    for (position, act) in operands.a.iter().chain(operands.q.iter()).enumerate() {
        pairs.push((act.id, position, act.author));
    }
    let (index, conflict) = normalize(pairs, |a, b| a == b);
    if let Some((_, id)) = conflict {
        return Err(failed(RefusedOperand::ConflictingAct(id)));
    }
    Ok(index)
}

fn word_index(
    operands: &Operands<'_>,
) -> Result<SortedIndex<ActId, Vec<DeclaredWord>>, PreparationFault> {
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, operands.words.len());
    for (position, row) in operands.words.iter().enumerate() {
        let mut words = crate::storage::copy_slice(row.words);
        words.sort_unstable();
        words.dedup();
        pairs.push((row.act, position, words));
    }
    pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut entries = Vec::new();
    reserve_exact(&mut entries, pairs.len());
    let mut conflict = None;
    for (act, position, value) in pairs {
        if let Some((old_act, old_value)) = entries.last()
            && *old_act == act
        {
            if old_value != &value && conflict.is_none_or(|(earlier, _)| position < earlier) {
                conflict = Some((position, act));
            }
        } else {
            entries.push((act, value));
        }
    }
    if let Some((_, act)) = conflict {
        return Err(failed(RefusedOperand::ConflictingWords(act)));
    }
    Ok(SortedIndex::from_entries(entries))
}

fn row_index<'a>(
    coordinates: &'a [Coordinate<'a>],
) -> Result<SortedIndex<TokenAsset, Option<&'a TokenRow<'a>>>, PreparationFault> {
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, coordinates.len());
    let mut invalid = None;
    for (position, coordinate) in coordinates.iter().enumerate() {
        let asset = coordinate.asset();
        let value = match coordinate {
            Coordinate::Absent(_) => None,
            Coordinate::Present(row) => {
                if !row.sets.windows(2).all(|pair| pair[0] < pair[1]) {
                    invalid = Some((position, RefusedOperand::InvalidSetOrder(row.sets[0])));
                    break;
                }
                Some(row)
            }
        };
        pairs.push((asset, position, value));
    }
    let (index, conflict) = normalize(pairs, |a: Option<&TokenRow<'_>>, b| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.sets == b.sets,
        _ => false,
    });
    if let Some((position, asset)) = conflict
        && invalid.is_none_or(|(later, _)| position < later)
    {
        return Err(failed(RefusedOperand::ConflictingCoordinate(asset)));
    }
    if let Some((_, reason)) = invalid {
        return Err(failed(reason));
    }
    Ok(index)
}

fn target_index<'a>(
    coordinates: &'a [TargetCoordinate<'a>],
) -> Result<SortedIndex<OpaqueTarget, Option<&'a TargetTotal<'a>>>, PreparationFault> {
    // (´alg:rvalues:prepare´) Keep target coverage independent of token coordinates.
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, coordinates.len());
    for (position, coordinate) in coordinates.iter().enumerate() {
        let target = coordinate.target();
        let value = match coordinate {
            TargetCoordinate::Absent(_) => None,
            TargetCoordinate::Present(row) => Some(row),
        };
        pairs.push((target, position, value));
    }
    let (index, conflict) = normalize(pairs, |a: Option<&TargetTotal<'_>>, b| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => amount::compare(a.amount.amount(), b.amount.amount()).is_eq(),
        _ => false,
    });
    if let Some((_, target)) = conflict {
        return Err(failed(RefusedOperand::ConflictingTarget(target)));
    }
    Ok(index)
}

fn set_index<'a>(
    named: &'a [oracle_reading_types::NamedWords<'a>],
) -> Result<SortedIndex<KeySetName, &'a [DeclaredWord]>, PreparationFault> {
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, named.len());
    let mut invalid = None;
    for (position, row) in named.iter().enumerate() {
        if row.words.is_empty() || !row.words.windows(2).all(|pair| pair[0] < pair[1]) {
            invalid = Some((position, RefusedOperand::InvalidSetOrder(row.name)));
            break;
        }
        pairs.push((row.name, position, row.words));
    }
    let (index, conflict) = normalize(pairs, |a, b| a == b);
    if let Some((position, name)) = conflict
        && invalid.is_none_or(|(later, _)| position < later)
    {
        return Err(failed(RefusedOperand::ConflictingSet(name)));
    }
    if let Some((_, reason)) = invalid {
        return Err(failed(reason));
    }
    Ok(index)
}

fn incidence_index(
    sets: &SortedIndex<KeySetName, &[DeclaredWord]>,
) -> SortedIndex<DeclaredWord, Vec<KeySetName>> {
    // (´alg:rvalues:prepare´) Gather and group one complete word/name batch.
    let mut count = 0usize;
    for (_, words) in sets.iter() {
        count = count
            .checked_add(words.len())
            .unwrap_or_else(|| panic!("unable to allocate more memory"));
    }
    let mut pairs = Vec::new();
    reserve_exact(&mut pairs, count);
    for (name, words) in sets.iter() {
        for word in *words {
            pairs.push((*word, *name));
        }
    }
    pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut entries = Vec::new();
    reserve_exact(&mut entries, pairs.len());
    let mut first = 0usize;
    while first < pairs.len() {
        let word = pairs[first].0;
        let mut end = first + 1;
        while end < pairs.len() && pairs[end].0 == word {
            end += 1;
        }
        let mut names = Vec::new();
        reserve_exact(&mut names, end - first);
        for (_, name) in &pairs[first..end] {
            names.push(*name);
        }
        entries.push((word, names));
        first = end;
    }
    SortedIndex::from_entries(entries)
}

pub(crate) fn prepare<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
) -> Result<Prepared<'a, 'b, B>, PreparationFault> {
    // (´case:rvalues:completeness´) (´postc:rvalues:prepare´)
    let (target_values, coordinate_values, named_values, word) = match position {
        PositionInput::Absent => return Err(PreparationFault::NoReading),
        PositionInput::Unavailable => return Err(PreparationFault::Unable(UnableNeed::Position)),
        _ => position.selected().expect("selected position has values"),
    };

    let openings = opening_index(operands)?;
    let acts = act_index(operands)?;
    let new_acts = first_new_acts(operands.a, operands.q);
    for author in operands
        .a
        .iter()
        .map(|act| act.author)
        .chain(new_acts.iter().map(|act| act.author))
    {
        if !openings.contains_key(&author) {
            return Err(failed(RefusedOperand::MissingOpening(author)));
        }
    }

    let words = word_index(operands)?;
    for act in &new_acts {
        if !words.contains_key(&act.id) {
            return Err(failed(RefusedOperand::MissingWords(act.id)));
        }
    }

    let totals = target_index(target_values)?;
    let rows = row_index(coordinate_values)?;
    for row in operands.frame {
        if !totals.contains_key(&row.target) {
            return Err(PreparationFault::Unable(UnableNeed::TargetCoordinate(
                row.target,
            )));
        }
    }
    for author in operands
        .a
        .iter()
        .map(|act| act.author)
        .chain(new_acts.iter().map(|act| act.author))
    {
        let asset = openings[&author];
        if !rows.contains_key(&asset) {
            return Err(PreparationFault::Unable(UnableNeed::Coordinate(asset)));
        }
    }

    let sets = set_index(named_values)?;
    for row in rows.values().flatten() {
        for name in row.sets {
            if !sets.contains_key(name) {
                return Err(PreparationFault::Unable(UnableNeed::NamedSet(*name)));
            }
        }
    }

    let incidence = incidence_index(&sets);

    Ok(Prepared {
        operands,
        _position: position,
        _basis: basis,
        word,
        openings,
        acts,
        new_acts,
        totals,
        rows,
        _sets: sets,
        incidence,
        words,
        memo: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Outcome, read};
    use oracle_reading_types::{
        ActWords, FrameAmount, FrameRow, GrossAmount, NamedWords, Opening, RootName,
        TargetCoordinate, TargetTotal,
    };

    fn bytes(last: u8) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[31] = last;
        bytes
    }

    #[derive(Debug, Eq, PartialEq)]
    enum Tag {
        NoReading,
        Position,
        MissingOpening,
        ConflictingOpening,
        MissingWords,
        EmptyWords,
        MissingSet,
        AbsentAsset,
    }

    fn tag(outcome: Outcome) -> Tag {
        match outcome {
            Outcome::NoReading => Tag::NoReading,
            Outcome::Unable(UnableNeed::Position) => Tag::Position,
            Outcome::Refused(RefusedOperand::MissingOpening(_)) => Tag::MissingOpening,
            Outcome::Refused(RefusedOperand::ConflictingOpening(_)) => Tag::ConflictingOpening,
            Outcome::Refused(RefusedOperand::MissingWords(_)) => Tag::MissingWords,
            Outcome::Unable(UnableNeed::NamedSet(_)) => Tag::MissingSet,
            Outcome::Compared(checks) if !checks.naming() => Tag::AbsentAsset,
            Outcome::Compared(checks) if !checks.authority() => Tag::EmptyWords,
            other => panic!("unexpected outcome: {other:?}"),
        }
    }

    /// ´test:unit:preparation-distinguishes-completeness-outcomes´
    #[test]
    fn preparation_distinguishes_completeness_outcomes() {
        // (´verif:rvalues:preparation´)
        let a = TokenAsset::from_bytes(bytes(1));
        let b = TokenAsset::from_bytes(bytes(2));
        let x = ActorName::from_bytes(bytes(1));
        let s = KeySetName::from_bytes(bytes(1));
        let d = DeclaredWord::from_bytes(bytes(1));
        let act = Act {
            id: ActId::from_bytes(bytes(1)),
            author: x,
        };
        let q = [act];
        let openings = [Opening {
            author: x,
            asset: a,
        }];
        let conflicting = [
            Opening {
                author: x,
                asset: a,
            },
            Opening {
                author: x,
                asset: b,
            },
        ];
        let words = [ActWords {
            act: act.id,
            words: &[d],
        }];
        let empty_words = [ActWords {
            act: act.id,
            words: &[],
        }];
        let rows = [Coordinate::Present(TokenRow {
            asset: a,
            sets: &[s],
        })];
        let s2 = KeySetName::from_bytes(bytes(2));
        let two_set_rows = [Coordinate::Present(TokenRow {
            asset: a,
            sets: &[s, s2],
        })];
        let absent_rows = [Coordinate::Absent(a)];
        let named = [NamedWords {
            name: s,
            words: &[d],
        }];
        let selected = PositionInput::Proposed {
            totals: &[],
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let missing_set = PositionInput::Proposed {
            totals: &[],
            rows: &two_set_rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let absent_asset = PositionInput::Proposed {
            totals: &[],
            rows: &absent_rows,
            sets: &[],
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let base = Operands {
            root: RootName::from_bytes(bytes(1)),
            frame: &[],
            q: &q,
            a: &[],
            openings: &openings,
            words: &words,
        };
        let no_opening = Operands {
            openings: &[],
            ..base
        };
        let bad_opening = Operands {
            openings: &conflicting,
            ..base
        };
        let no_words = Operands { words: &[], ..base };
        let empty = Operands {
            words: &empty_words,
            ..base
        };
        let cases = [
            (
                "absent position",
                base,
                PositionInput::Absent,
                Tag::NoReading,
            ),
            (
                "unavailable position",
                base,
                PositionInput::Unavailable,
                Tag::Position,
            ),
            ("missing opening", no_opening, selected, Tag::MissingOpening),
            (
                "conflicting opening",
                bad_opening,
                selected,
                Tag::ConflictingOpening,
            ),
            ("missing word set", no_words, selected, Tag::MissingWords),
            ("empty word set", empty, selected, Tag::EmptyWords),
            (
                "missing named set despite a matching set",
                base,
                missing_set,
                Tag::MissingSet,
            ),
            (
                "explicit absent asset",
                base,
                absent_asset,
                Tag::AbsentAsset,
            ),
        ];
        for (name, operands, position, expected) in cases {
            let result = read(&operands, &position, &());
            assert_eq!(tag(result.outcome), expected, "{name}");
        }
        // (´verif:rvalues:preparation´) Equal repeats coalesce across completed batches.
        let equal_openings = [openings[0], openings[0]];
        let equal_acts = [act, act];
        let equal_words = [
            ActWords {
                act: act.id,
                words: &[d, d],
            },
            ActWords {
                act: act.id,
                words: &[d],
            },
        ];
        let equal_rows = [rows[0], rows[0]];
        let equal_named = [named[0], named[0]];
        let repeated = Operands {
            q: &equal_acts,
            openings: &equal_openings,
            words: &equal_words,
            ..base
        };
        let repeated_position = PositionInput::Proposed {
            totals: &[],
            rows: &equal_rows,
            sets: &equal_named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&repeated, &repeated_position, &()).outcome,
            Outcome::Compared(_)
        ));

        let other_author = ActorName::from_bytes(bytes(2));
        let conflicting_acts = [
            act,
            Act {
                id: act.id,
                author: other_author,
            },
        ];
        let bad_acts = Operands {
            q: &conflicting_acts,
            ..base
        };
        assert!(matches!(
            read(&bad_acts, &selected, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingAct(id)) if id == act.id
        ));
        let other_word = DeclaredWord::from_bytes(bytes(2));
        let conflicting_words = [
            ActWords {
                act: act.id,
                words: &[d],
            },
            ActWords {
                act: act.id,
                words: &[other_word],
            },
        ];
        let bad_words = Operands {
            words: &conflicting_words,
            ..base
        };
        assert!(matches!(
            read(&bad_words, &selected, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingWords(id)) if id == act.id
        ));

        let different = Coordinate::Absent(a);
        let malformed = Coordinate::Present(TokenRow {
            asset: a,
            sets: &[s2, s],
        });
        let earlier_conflict = [rows[0], different, malformed];
        let conflict_position = PositionInput::Proposed {
            totals: &[],
            rows: &earlier_conflict,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&base, &conflict_position, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingCoordinate(asset)) if asset == a
        ));
        let malformed_repeat = [rows[0], malformed];
        let malformed_position = PositionInput::Proposed {
            totals: &[],
            rows: &malformed_repeat,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&base, &malformed_position, &()).outcome,
            Outcome::Refused(RefusedOperand::InvalidSetOrder(name)) if name == s2
        ));
        let invalid_named = [NamedWords {
            name: s,
            words: &[other_word, d],
        }];
        let invalid_position = PositionInput::Proposed {
            totals: &[],
            rows: &rows,
            sets: &invalid_named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&base, &invalid_position, &()).outcome,
            Outcome::Refused(RefusedOperand::InvalidSetOrder(name)) if name == s
        ));

        // (´verif:rvalues:preparation´) A conflicting named set is reported
        // before a later malformed set, regardless of the index's key order.
        let conflicting_sets = [
            named[0],
            NamedWords {
                name: s,
                words: &[other_word],
            },
        ];
        let conflict_position = PositionInput::Proposed {
            totals: &[],
            rows: &rows,
            sets: &conflicting_sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&base, &conflict_position, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingSet(name)) if name == s
        ));
        let conflict_then_unordered = [
            conflicting_sets[0],
            conflicting_sets[1],
            NamedWords {
                name: s2,
                words: &[other_word, d],
            },
        ];
        let conflict_position = PositionInput::Proposed {
            totals: &[],
            rows: &rows,
            sets: &conflict_then_unordered,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&base, &conflict_position, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingSet(name)) if name == s
        ));
        assert_eq!(openings[0].asset, a);
        assert_eq!(rows[0].asset(), a);

        // (´verif:rvalues:preparation´) Frame coverage uses only the target domain.
        let target = OpaqueTarget::from_bytes(*a.as_bytes());
        let frame = [FrameRow {
            target,
            amount: FrameAmount::from_magnitude(&[]),
        }];
        let frame_only = Operands {
            frame: &frame,
            q: &[],
            openings: &[],
            words: &[],
            ..base
        };
        let no_target = PositionInput::Proposed {
            totals: &[],
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(read(&frame_only, &no_target, &()).outcome,
            Outcome::Unable(UnableNeed::TargetCoordinate(key)) if key == target));
        let absent_target = [TargetCoordinate::Absent(target)];
        let absent = PositionInput::Proposed {
            totals: &absent_target,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(read(&frame_only, &absent, &()).outcome,
            Outcome::Compared(checks) if checks.frame()));
        let nonzero_frame = [FrameRow {
            target,
            amount: FrameAmount::from_magnitude(&[1]),
        }];
        let nonzero_frame_only = Operands {
            frame: &nonzero_frame,
            ..frame_only
        };
        assert!(matches!(read(&nonzero_frame_only, &absent, &()).outcome,
            Outcome::Compared(checks) if !checks.frame()));
        let zero = [TargetCoordinate::Present(TargetTotal {
            target,
            amount: GrossAmount::from_magnitude(&[0, 0]),
        })];
        let zero_position = PositionInput::Proposed {
            totals: &zero,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        // (´verif:rvalues:preparation´) Present zero is valid and differs from Absent.
        assert!(matches!(read(&frame_only, &zero_position, &()).outcome,
            Outcome::Compared(checks) if checks.frame()));
        let conflicted = [zero[0], TargetCoordinate::Absent(target)];
        let conflict_position = PositionInput::Proposed {
            totals: &conflicted,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(read(&frame_only, &conflict_position, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingTarget(key)) if key == target));
        let positive = TargetCoordinate::Present(TargetTotal {
            target,
            amount: GrossAmount::from_magnitude(&[0, 2]),
        });
        let equal = TargetCoordinate::Present(TargetTotal {
            target,
            amount: GrossAmount::from_magnitude(&[2]),
        });
        let equal_rows = [positive, equal];
        let equal_position = PositionInput::Proposed {
            totals: &equal_rows,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&frame_only, &equal_position, &()).outcome,
            Outcome::Compared(_)
        ));
        let two_frame = [FrameRow {
            target,
            amount: FrameAmount::from_magnitude(&[2]),
        }];
        let positive_frame_only = Operands {
            frame: &two_frame,
            ..frame_only
        };
        let no_tokens = PositionInput::Proposed {
            totals: &equal_rows,
            rows: &[],
            sets: &[],
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(
            matches!(read(&positive_frame_only, &no_tokens, &()).outcome,
            Outcome::Compared(checks) if checks.frame())
        );
        let conflict_rows = [positive, TargetCoordinate::Absent(target)];
        let conflict_position = PositionInput::Proposed {
            totals: &conflict_rows,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(read(&frame_only, &conflict_position, &()).outcome,
            Outcome::Refused(RefusedOperand::ConflictingTarget(key)) if key == target));
    }
}
