//! Complete supplied-subject preparation (´sig:rvalues:prepare´) (´alg:rvalues:prepare´).

use std::collections::{BTreeMap, BTreeSet};

use oracle_reading_types::{
    Act, ActId, ActorName, CommitmentWord, Coordinate, DeclaredWord, KeySetName, NewRow, Operands,
    PositionInput, TokenAsset,
};

use crate::amount;
use crate::storage::reserve_exact;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusedOperand {
    MissingOpening(ActorName),
    ConflictingOpening(ActorName),
    ConflictingAct(ActId),
    MissingWords(ActId),
    ConflictingWords(ActId),
    ConflictingCoordinate(TokenAsset),
    ConflictingSet(KeySetName),
    InvalidSetOrder(KeySetName),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnableNeed {
    Position,
    Coordinate(TokenAsset),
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
    pub(crate) openings: BTreeMap<ActorName, TokenAsset>,
    pub(crate) acts: BTreeMap<ActId, ActorName>,
    pub(crate) new_acts: Vec<Act>,
    pub(crate) rows: BTreeMap<TokenAsset, Option<&'a NewRow<'a>>>,
    pub(crate) _sets: BTreeMap<KeySetName, &'a [DeclaredWord]>,
    pub(crate) incidence: BTreeMap<DeclaredWord, Vec<KeySetName>>,
    pub(crate) words: BTreeMap<ActId, BTreeSet<DeclaredWord>>,
    pub(crate) memo: BTreeMap<(TokenAsset, DeclaredWord), bool>,
}

pub(crate) fn prepare<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
) -> Result<Prepared<'a, 'b, B>, PreparationFault> {
    // (´case:rvalues:completeness´) (´postc:rvalues:prepare´)
    let (coordinate_values, named_values, word) = match position {
        PositionInput::Absent => return Err(PreparationFault::NoReading),
        PositionInput::Unavailable => return Err(PreparationFault::Unable(UnableNeed::Position)),
        _ => position.selected().expect("selected position has values"),
    };

    let mut openings = BTreeMap::new();
    for opening in operands.openings {
        if openings
            .insert(opening.author, opening.asset)
            .is_some_and(|existing| existing != opening.asset)
        {
            return Err(PreparationFault::Refused(
                RefusedOperand::ConflictingOpening(opening.author),
            ));
        }
    }
    let mut acts = BTreeMap::new();
    for act in operands.a {
        if acts
            .insert(act.id, act.author)
            .is_some_and(|existing| existing != act.author)
        {
            return Err(PreparationFault::Refused(RefusedOperand::ConflictingAct(
                act.id,
            )));
        }
    }
    let mut new_acts = Vec::new();
    reserve_exact(&mut new_acts, operands.q.len());
    for act in operands.q {
        let previous = acts.insert(act.id, act.author);
        if previous.is_some_and(|existing| existing != act.author) {
            return Err(PreparationFault::Refused(RefusedOperand::ConflictingAct(
                act.id,
            )));
        }
        if previous.is_none() {
            new_acts.push(*act);
        }
    }
    for author in operands
        .frame
        .iter()
        .map(|row| row.author)
        .chain(operands.a.iter().map(|act| act.author))
        .chain(new_acts.iter().map(|act| act.author))
    {
        if !openings.contains_key(&author) {
            return Err(PreparationFault::Refused(RefusedOperand::MissingOpening(
                author,
            )));
        }
    }

    let mut words = BTreeMap::<ActId, BTreeSet<DeclaredWord>>::new();
    for row in operands.words {
        let mut value = BTreeSet::new();
        for word in row.words {
            value.insert(*word);
        }
        match words.get(&row.act) {
            Some(existing) if existing != &value => {
                return Err(PreparationFault::Refused(RefusedOperand::ConflictingWords(
                    row.act,
                )));
            }
            Some(_) => {}
            None => {
                words.insert(row.act, value);
            }
        }
    }
    for act in &new_acts {
        if !words.contains_key(&act.id) {
            return Err(PreparationFault::Refused(RefusedOperand::MissingWords(
                act.id,
            )));
        }
    }

    let mut rows = BTreeMap::new();
    for coordinate in coordinate_values {
        let asset = coordinate.asset();
        let value = match coordinate {
            Coordinate::Absent(_) => None,
            Coordinate::Present(row) => {
                if !row.sets.windows(2).all(|pair| pair[0] < pair[1]) {
                    return Err(PreparationFault::Refused(RefusedOperand::InvalidSetOrder(
                        row.sets[0],
                    )));
                }
                Some(row)
            }
        };
        if let Some(existing) = rows.insert(asset, value) {
            let same = match (existing, value) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.sets == b.sets && amount::compare(a.gross.amount(), b.gross.amount()).is_eq()
                }
                _ => false,
            };
            if !same {
                return Err(PreparationFault::Refused(
                    RefusedOperand::ConflictingCoordinate(asset),
                ));
            }
        }
    }
    for author in operands
        .frame
        .iter()
        .map(|row| row.author)
        .chain(operands.a.iter().map(|act| act.author))
        .chain(new_acts.iter().map(|act| act.author))
    {
        let asset = openings[&author];
        if !rows.contains_key(&asset) {
            return Err(PreparationFault::Unable(UnableNeed::Coordinate(asset)));
        }
    }

    let mut sets = BTreeMap::new();
    for named in named_values {
        if named.words.is_empty() || !named.words.windows(2).all(|pair| pair[0] < pair[1]) {
            return Err(PreparationFault::Refused(RefusedOperand::InvalidSetOrder(
                named.name,
            )));
        }
        if sets
            .insert(named.name, named.words)
            .is_some_and(|old| old != named.words)
        {
            return Err(PreparationFault::Refused(RefusedOperand::ConflictingSet(
                named.name,
            )));
        }
    }
    for row in rows.values().flatten() {
        for name in row.sets {
            if !sets.contains_key(name) {
                return Err(PreparationFault::Unable(UnableNeed::NamedSet(*name)));
            }
        }
    }

    // (´alg:rvalues:charge´) Count every incidence before reserving its destination list.
    let mut counts = BTreeMap::<DeclaredWord, usize>::new();
    for declared in sets.values() {
        for word in *declared {
            let count = counts.entry(*word).or_default();
            *count = count
                .checked_add(1)
                .unwrap_or_else(|| panic!("unable to allocate more memory"));
        }
    }
    let mut incidence = BTreeMap::<DeclaredWord, Vec<KeySetName>>::new();
    for (word, count) in counts {
        let mut names = Vec::new();
        reserve_exact(&mut names, count);
        incidence.insert(word, names);
    }
    for (name, declared) in &sets {
        for word in *declared {
            incidence.get_mut(word).expect("counted word").push(*name);
        }
    }

    Ok(Prepared {
        operands,
        _position: position,
        _basis: basis,
        word,
        openings,
        acts,
        new_acts,
        rows,
        _sets: sets,
        incidence,
        words,
        memo: BTreeMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Outcome, read};
    use oracle_reading_types::{ActWords, GrossAmount, NamedWords, Opening, RootName};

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
        let rows = [Coordinate::Present(NewRow {
            asset: a,
            gross: GrossAmount::from_magnitude(&[1]),
            sets: &[s],
        })];
        let s2 = KeySetName::from_bytes(bytes(2));
        let two_set_rows = [Coordinate::Present(NewRow {
            asset: a,
            gross: GrossAmount::from_magnitude(&[1]),
            sets: &[s, s2],
        })];
        let absent_rows = [Coordinate::Absent(a)];
        let named = [NamedWords {
            name: s,
            words: &[d],
        }];
        let selected = PositionInput::Proposed {
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let missing_set = PositionInput::Proposed {
            rows: &two_set_rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let absent_asset = PositionInput::Proposed {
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
        assert_eq!(openings[0].asset, a);
        assert_eq!(rows[0].asset(), a);
    }
}
