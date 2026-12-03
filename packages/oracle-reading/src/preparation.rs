//! Complete supplied-subject preparation (´sig:rvalues:prepare´) (´alg:rvalues:prepare´).

use std::collections::{BTreeMap, BTreeSet};

use oracle_reading_types::{
    Act, ActId, ActorName, CommitmentWord, Coordinate, DeclaredWord, KeySetName, NamedWords,
    NewRow, Operands, PositionInput, TokenAsset,
};

use crate::amount;
use crate::budget::MembershipBudget;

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
    Exhausted,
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
    pub(crate) reservation: usize,
}

impl<B> Prepared<'_, '_, B> {
    pub(crate) fn release(self, budget: &mut MembershipBudget) {
        let reservation = self.reservation;
        drop(self);
        budget.release_temp(reservation);
    }
}

fn charged(budget: &mut MembershipBudget, bytes: usize) -> Result<(), PreparationFault> {
    budget
        .charge_input_work(
            bytes,
            bytes
                .checked_add(1)
                .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
        )
        .map_err(|_| PreparationFault::Unable(UnableNeed::Exhausted))
}

fn reserve_size(
    operands: &Operands<'_>,
    rows: &[Coordinate<'_>],
    sets: &[NamedWords<'_>],
) -> Result<usize, PreparationFault> {
    let entries = operands
        .openings
        .len()
        .checked_add(operands.q.len())
        .and_then(|n| n.checked_add(operands.a.len()))
        .and_then(|n| n.checked_add(operands.words.len()))
        .and_then(|n| n.checked_add(rows.len()))
        .and_then(|n| n.checked_add(sets.len()))
        .and_then(|n| n.checked_add(operands.frame.len()))
        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?;
    let incidences = sets
        .iter()
        .try_fold(0usize, |n, set| n.checked_add(set.words.len()))
        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?;
    let supplied_words = operands
        .words
        .iter()
        .try_fold(0usize, |n, row| n.checked_add(row.words.len()))
        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?;
    // Conservative BTreeMap node and Vec allocation allowance, including memo growth. Like the
    // fold's row charge, it assumes the standard library's node shape (´cav:rvalues:allocation´).
    entries
        .checked_mul(1024)
        .and_then(|n| n.checked_add(incidences.checked_mul(256)?))
        .and_then(|n| n.checked_add(supplied_words.checked_mul(256)?))
        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))
}

pub(crate) fn prepare<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
    budget: &mut MembershipBudget,
) -> Result<Prepared<'a, 'b, B>, PreparationFault> {
    // (´case:rvalues:completeness´) (´postc:rvalues:prepare´)
    let (coordinate_values, named_values, word) = match position {
        PositionInput::Absent => return Err(PreparationFault::NoReading),
        PositionInput::Unavailable => return Err(PreparationFault::Unable(UnableNeed::Position)),
        _ => position.selected().expect("selected position has values"),
    };
    charged(budget, 64)?;
    for frame in operands.frame {
        charged(
            budget,
            32usize
                .checked_add(frame.amount.amount().magnitude().len())
                .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
        )?;
    }
    for _ in operands.q {
        charged(budget, 64)?;
    }
    for _ in operands.a {
        charged(budget, 64)?;
    }
    for _ in operands.openings {
        charged(budget, 64)?;
    }
    for entry in operands.words {
        charged(
            budget,
            32usize
                .checked_add(
                    entry
                        .words
                        .len()
                        .checked_mul(32)
                        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
                )
                .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
        )?;
    }
    for row in coordinate_values {
        match row {
            Coordinate::Absent(_) => charged(budget, 32)?,
            Coordinate::Present(value) => charged(
                budget,
                32usize
                    .checked_add(value.gross.amount().magnitude().len())
                    .and_then(|n| n.checked_add(value.sets.len().checked_mul(32)?))
                    .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
            )?,
        }
    }
    for row in named_values {
        charged(
            budget,
            32usize
                .checked_add(
                    row.words
                        .len()
                        .checked_mul(32)
                        .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
                )
                .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
        )?;
    }

    let reservation = reserve_size(operands, coordinate_values, named_values)?;
    budget
        .reserve_temp(reservation)
        .map_err(|_| PreparationFault::Unable(UnableNeed::Exhausted))?;
    let result = build(
        operands,
        position,
        basis,
        (coordinate_values, named_values, word),
        budget,
        reservation,
    );
    if result.is_err() {
        budget.release_temp(reservation);
    }
    result
}

fn build<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
    selected: (&'a [Coordinate<'a>], &'a [NamedWords<'a>], CommitmentWord),
    budget: &mut MembershipBudget,
    reservation: usize,
) -> Result<Prepared<'a, 'b, B>, PreparationFault> {
    let (coordinate_values, named_values, word) = selected;
    let exhausted = |_| PreparationFault::Unable(UnableNeed::Exhausted);
    let mut openings = BTreeMap::new();
    for opening in operands.openings {
        budget
            .ordered(
                openings.len(),
                32,
                core::mem::size_of::<(ActorName, TokenAsset)>(),
            )
            .map_err(exhausted)?;
        match openings.insert(opening.author, opening.asset) {
            Some(existing) if existing != opening.asset => {
                return Err(PreparationFault::Refused(
                    RefusedOperand::ConflictingOpening(opening.author),
                ));
            }
            _ => {}
        }
    }
    let mut acts = BTreeMap::new();
    for act in operands.a {
        budget
            .ordered(acts.len(), 32, core::mem::size_of::<(ActId, ActorName)>())
            .map_err(exhausted)?;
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
    for act in operands.q {
        budget
            .ordered(acts.len(), 32, core::mem::size_of::<(ActId, ActorName)>())
            .map_err(exhausted)?;
        // A first insertion is an identity outside A and not yet seen in Q.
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
        budget.ordered(openings.len(), 32, 0).map_err(exhausted)?;
        if !openings.contains_key(&author) {
            return Err(PreparationFault::Refused(RefusedOperand::MissingOpening(
                author,
            )));
        }
    }
    let mut words = BTreeMap::<ActId, BTreeSet<DeclaredWord>>::new();
    for row in operands.words {
        for index in 0..row.words.len() {
            budget
                .ordered(index, 32, core::mem::size_of::<DeclaredWord>())
                .map_err(exhausted)?;
        }
        let value: BTreeSet<_> = row.words.iter().copied().collect();
        budget.ordered(words.len(), 32, 0).map_err(exhausted)?;
        match words.get(&row.act) {
            Some(existing) => {
                budget
                    .work(
                        value
                            .len()
                            .checked_mul(33)
                            .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
                    )
                    .map_err(exhausted)?;
                if existing != &value {
                    return Err(PreparationFault::Refused(RefusedOperand::ConflictingWords(
                        row.act,
                    )));
                }
            }
            None => {
                budget
                    .ordered(
                        words.len(),
                        32,
                        core::mem::size_of::<(ActId, BTreeSet<DeclaredWord>)>(),
                    )
                    .map_err(exhausted)?;
                words.insert(row.act, value);
            }
        }
    }
    for act in &new_acts {
        budget.ordered(words.len(), 32, 0).map_err(exhausted)?;
        if !words.contains_key(&act.id) {
            return Err(PreparationFault::Refused(RefusedOperand::MissingWords(
                act.id,
            )));
        }
    }
    let mut rows = BTreeMap::new();
    for coordinate in coordinate_values {
        let asset = coordinate.asset();
        budget
            .ordered(
                rows.len(),
                32,
                core::mem::size_of::<(TokenAsset, Option<&NewRow<'_>>)>(),
            )
            .map_err(exhausted)?;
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
                    budget
                        .work(
                            a.sets
                                .len()
                                .checked_mul(32)
                                .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
                        )
                        .map_err(exhausted)?;
                    a.sets == b.sets
                        && amount::compare(a.gross.amount(), b.gross.amount(), budget)
                            .map_err(exhausted)?
                            .is_eq()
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
        budget.ordered(openings.len(), 32, 0).map_err(exhausted)?;
        let asset = openings[&author];
        budget.ordered(rows.len(), 32, 0).map_err(exhausted)?;
        if !rows.contains_key(&asset) {
            return Err(PreparationFault::Unable(UnableNeed::Coordinate(asset)));
        }
    }
    let mut sets = BTreeMap::new();
    for named in named_values {
        budget
            .work(
                named
                    .words
                    .len()
                    .checked_mul(33)
                    .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
            )
            .map_err(exhausted)?;
        if named.words.is_empty() || !named.words.windows(2).all(|pair| pair[0] < pair[1]) {
            return Err(PreparationFault::Refused(RefusedOperand::InvalidSetOrder(
                named.name,
            )));
        }
        budget
            .ordered(
                sets.len(),
                32,
                core::mem::size_of::<(KeySetName, &[DeclaredWord])>(),
            )
            .map_err(exhausted)?;
        budget
            .work(
                named
                    .words
                    .len()
                    .checked_mul(32)
                    .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
            )
            .map_err(exhausted)?;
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
        budget.work(1).map_err(exhausted)?;
        for name in row.sets {
            budget.ordered(sets.len(), 32, 0).map_err(exhausted)?;
            if !sets.contains_key(name) {
                return Err(PreparationFault::Unable(UnableNeed::NamedSet(*name)));
            }
        }
    }
    let mut incidence = BTreeMap::<DeclaredWord, Vec<KeySetName>>::new();
    for (name, declared) in &sets {
        budget.work(1).map_err(exhausted)?;
        for word in *declared {
            budget
                .ordered(
                    incidence.len(),
                    32,
                    core::mem::size_of::<(DeclaredWord, Vec<KeySetName>)>(),
                )
                .map_err(exhausted)?;
            budget.work(32).map_err(exhausted)?;
            incidence.entry(*word).or_default().push(*name);
        }
    }
    for names in incidence.values_mut() {
        budget.work(1).map_err(exhausted)?;
        for _ in 0..names.len() {
            budget.ordered(names.len(), 32, 0).map_err(exhausted)?;
        }
        budget
            .work(
                names
                    .len()
                    .checked_mul(33)
                    .ok_or(PreparationFault::Unable(UnableNeed::Exhausted))?,
            )
            .map_err(exhausted)?;
        names.sort_unstable();
        names.dedup();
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
        reservation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MembershipCeilings, Outcome, read};
    use oracle_reading_types::{ActWords, GrossAmount, Opening, RootName};

    fn bytes(last: u8) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[31] = last;
        bytes
    }

    fn limits() -> MembershipCeilings {
        MembershipCeilings {
            input_bytes: 100_000,
            work_units: 100_000,
            temporary_bytes: 100_000,
            resident_bytes: 100_000,
            output_bytes: 0,
        }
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
        Exhausted,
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
            Outcome::Unable(UnableNeed::Exhausted) => Tag::Exhausted,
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
                limits(),
                Tag::NoReading,
            ),
            (
                "unavailable position",
                base,
                PositionInput::Unavailable,
                limits(),
                Tag::Position,
            ),
            (
                "missing opening",
                no_opening,
                selected,
                limits(),
                Tag::MissingOpening,
            ),
            (
                "conflicting opening",
                bad_opening,
                selected,
                limits(),
                Tag::ConflictingOpening,
            ),
            (
                "missing word set",
                no_words,
                selected,
                limits(),
                Tag::MissingWords,
            ),
            ("empty word set", empty, selected, limits(), Tag::EmptyWords),
            (
                "missing named set despite a matching set",
                base,
                missing_set,
                limits(),
                Tag::MissingSet,
            ),
            (
                "explicit absent asset",
                base,
                absent_asset,
                limits(),
                Tag::AbsentAsset,
            ),
            (
                "exhausted reservation",
                base,
                selected,
                MembershipCeilings {
                    temporary_bytes: 0,
                    ..limits()
                },
                Tag::Exhausted,
            ),
        ];
        for (name, operands, position, ceilings, expected) in cases {
            let result = read(&operands, &position, &(), ceilings);
            assert_eq!(tag(result.outcome), expected, "{name}");
        }
        assert_eq!(openings[0].asset, a);
        assert_eq!(rows[0].asset(), a);
    }
}
