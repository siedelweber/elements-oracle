//! Four comparisons over one prepared subject (´sig:rcompare:compare´).

use core::cmp::Ordering;
use std::collections::BTreeMap;

use oracle_reading_types::{
    ActorName, CommitmentWord, Operands, PositionInput, RootName, TokenAsset,
};

use crate::amount;
use crate::budget::{Exhausted, MembershipBudget, MembershipCeilings, MembershipUsage};
use crate::membership;
use crate::preparation::{PreparationFault, Prepared, RefusedOperand, UnableNeed, prepare};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    Holds,
    Fails,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FourChecks {
    order: bool,
    frame: bool,
    authority: bool,
    naming: bool,
    verdict: Verdict,
}

impl FourChecks {
    pub const fn order(&self) -> bool {
        self.order
    }
    pub const fn frame(&self) -> bool {
        self.frame
    }
    pub const fn authority(&self) -> bool {
        self.authority
    }
    pub const fn naming(&self) -> bool {
        self.naming
    }
    pub const fn verdict(&self) -> Verdict {
        self.verdict
    }

    fn from_slots(slots: [Option<bool>; 4], reported: bool) -> Self {
        // (´inv:oracleread:four-comparisons´)
        debug_assert!(complete(slots, reported));
        let [Some(order), Some(frame), Some(authority), Some(naming)] = slots else {
            unreachable!("complete result slots")
        };
        Self {
            order,
            frame,
            authority,
            naming,
            verdict: if reported {
                Verdict::Holds
            } else {
                Verdict::Fails
            },
        }
    }
}

const fn complete(slots: [Option<bool>; 4], reported: bool) -> bool {
    match slots {
        [Some(order), Some(frame), Some(authority), Some(naming)] => {
            (order && frame && authority && naming) == reported
        }
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Compared(FourChecks),
    NoReading,
    Refused(RefusedOperand),
    Unable(UnableNeed),
}

/// Only read assembles a Reading, so its outcome keeps its subject and basis (´sig:rcompare:read´).
#[derive(Debug)]
pub struct Reading<'a, 'b, B> {
    pub(crate) operands: &'b Operands<'a>,
    pub(crate) position: &'b PositionInput<'a>,
    pub(crate) basis: &'b B,
    pub(crate) outcome: Outcome,
    pub(crate) usage: MembershipUsage,
}

impl<'a, 'b, B> Reading<'a, 'b, B> {
    pub const fn operands(&self) -> &'b Operands<'a> {
        self.operands
    }
    pub const fn position(&self) -> &'b PositionInput<'a> {
        self.position
    }
    pub const fn basis(&self) -> &'b B {
        self.basis
    }
    pub const fn outcome(&self) -> Outcome {
        self.outcome
    }
    pub const fn usage(&self) -> MembershipUsage {
        self.usage
    }
}

fn order(word: CommitmentWord, root: RootName) -> bool {
    root.as_bytes().iter().any(|byte| *byte != 0) && word.as_bytes() == root.as_bytes()
}

fn frame<B>(
    prepared: &Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    let mut holds = true;
    for row in prepared.operands.frame {
        budget.work(1)?;
        budget.ordered(prepared.openings.len(), 32, 0)?;
        let asset = prepared.openings[&row.author];
        budget.ordered(prepared.rows.len(), 32, 0)?;
        match prepared.rows.get(&asset).copied().flatten() {
            Some(selected) => {
                if amount::compare(row.amount.amount(), selected.gross.amount(), budget)?
                    != Ordering::Equal
                {
                    holds = false;
                }
            }
            None => holds = false,
        }
    }
    Ok(holds)
}

fn authority<B>(
    prepared: &mut Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    let mut holds = true;
    for index in 0..prepared.new_acts.len() {
        let act = prepared.new_acts[index];
        budget.work(1)?;
        budget.ordered(prepared.openings.len(), 32, 0)?;
        let asset = prepared.openings[&act.author];
        budget.ordered(prepared.rows.len(), 32, 0)?;
        if prepared.rows.get(&asset).copied().flatten().is_none() {
            holds = false;
            continue;
        }
        budget.ordered(prepared.words.len(), 32, 0)?;
        let word_set = &prepared.words[&act.id];
        let word_bytes = word_set.len().checked_mul(32).ok_or(Exhausted)?;
        budget.work(word_bytes)?;
        budget.reserve_temp(word_bytes)?;
        let words: Vec<_> = word_set.iter().copied().collect();
        let result = (|| {
            for word in words {
                if membership::contains(asset, word, prepared, budget)? {
                    return Ok(true);
                }
            }
            Ok(false)
        })();
        budget.release_temp(word_bytes);
        let matched = result?;
        if !matched {
            holds = false;
        }
    }
    Ok(holds)
}

fn naming<B>(
    prepared: &Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    let reservation = prepared.acts.len().checked_mul(256).ok_or(Exhausted)?;
    budget.reserve_temp(reservation)?;
    let result = naming_reserved(prepared, budget);
    budget.release_temp(reservation);
    result
}

fn naming_reserved<B>(
    prepared: &Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    let mut authors = BTreeMap::new();
    let mut holds = true;
    for author in prepared.acts.values().copied() {
        budget.work(1)?;
        budget.ordered(prepared.openings.len(), 32, 0)?;
        let asset = prepared.openings[&author];
        budget.ordered(prepared.rows.len(), 32, 0)?;
        if prepared.rows.get(&asset).copied().flatten().is_none() {
            holds = false;
        }
        budget.ordered(
            authors.len(),
            32,
            core::mem::size_of::<(TokenAsset, ActorName)>(),
        )?;
        if authors
            .insert(asset, author)
            .is_some_and(|prior| prior != author)
        {
            holds = false;
        }
    }
    Ok(holds)
}

fn compare<B>(
    prepared: &mut Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<FourChecks, Exhausted> {
    budget.work(64)?;
    let order = order(prepared.word, prepared.operands.root);
    let frame = frame(prepared, budget)?;
    let authority = authority(prepared, budget)?;
    let naming = naming(prepared, budget)?;
    let slots = [Some(order), Some(frame), Some(authority), Some(naming)];
    Ok(FourChecks::from_slots(
        slots,
        order && frame && authority && naming,
    ))
}

pub fn read<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
    limits: MembershipCeilings,
) -> Reading<'a, 'b, B> {
    // (´sig:rcompare:read´) (´inv:oracleanswers:grounds´)
    let mut budget = MembershipBudget::new(limits);
    let outcome = match prepare(operands, position, basis, &mut budget) {
        Err(PreparationFault::NoReading) => Outcome::NoReading,
        Err(PreparationFault::Refused(cause)) => Outcome::Refused(cause),
        Err(PreparationFault::Unable(need)) => Outcome::Unable(need),
        Ok(mut prepared) => {
            let result = compare(&mut prepared, &mut budget);
            prepared.release(&mut budget);
            match result {
                Ok(checks) => Outcome::Compared(checks),
                Err(_) => Outcome::Unable(UnableNeed::Exhausted),
            }
        }
    };
    Reading {
        operands,
        position,
        basis,
        outcome,
        usage: budget.usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FoldState, FoldView};
    use oracle_reading_types::{
        Act, ActId, ActWords, ActorName, Coordinate, DeclaredWord, EntryValues, FrameAmount,
        FrameRow, GrossAmount, Increment, KeySetName, NamedWords, NewRow, Opening, OriginValues,
        TokenAsset,
    };

    fn compared(operands: &Operands<'_>, position: &PositionInput<'_>) -> FourChecks {
        match read(operands, position, &(), limits()).outcome {
            Outcome::Compared(checks) => checks,
            other => panic!("expected a complete comparison, got {other:?}"),
        }
    }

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

    /// ´test:unit:four-predicates-change-independently´
    #[test]
    fn four_predicates_change_independently() {
        // (´verif:rcompare:predicates´)
        let a = TokenAsset::from_bytes(bytes(1));
        let b = TokenAsset::from_bytes(bytes(2));
        let x = ActorName::from_bytes(bytes(1));
        let y = ActorName::from_bytes(bytes(2));
        let old = Act {
            id: ActId::from_bytes(bytes(1)),
            author: x,
        };
        let new = Act {
            id: ActId::from_bytes(bytes(2)),
            author: y,
        };
        let d = DeclaredWord::from_bytes(bytes(1));
        let e = DeclaredWord::from_bytes(bytes(2));
        let s = KeySetName::from_bytes(bytes(1));
        let frame = [
            FrameRow {
                author: x,
                amount: FrameAmount::from_magnitude(&[7]),
            },
            FrameRow {
                author: y,
                amount: FrameAmount::from_magnitude(&[9]),
            },
        ];
        let q = [old, new];
        let a_list = [old];
        let openings = [
            Opening {
                author: x,
                asset: a,
            },
            Opening {
                author: y,
                asset: b,
            },
        ];
        let words = [ActWords {
            act: new.id,
            words: &[d, e],
        }];
        let operands = Operands {
            root: RootName::from_bytes(bytes(1)),
            frame: &frame,
            q: &q,
            a: &a_list,
            openings: &openings,
            words: &words,
        };
        let rows = [
            Coordinate::Present(NewRow {
                asset: a,
                gross: GrossAmount::from_magnitude(&[7]),
                sets: &[],
            }),
            Coordinate::Present(NewRow {
                asset: b,
                gross: GrossAmount::from_magnitude(&[9]),
                sets: &[s],
            }),
        ];
        let sets = [NamedWords {
            name: s,
            words: &[e],
        }];
        let position = PositionInput::Proposed {
            rows: &rows,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        let checks = compared(&operands, &position);
        assert_eq!(
            (
                checks.order(),
                checks.frame(),
                checks.authority(),
                checks.naming(),
                checks.verdict()
            ),
            (true, true, true, true, Verdict::Holds)
        );

        let wrong_root = Operands {
            root: RootName::from_bytes(bytes(2)),
            ..operands
        };
        let result = compared(&wrong_root, &position);
        assert_eq!(
            (
                result.order(),
                result.frame(),
                result.authority(),
                result.naming()
            ),
            (false, true, true, true)
        );
        let zero_root = Operands {
            root: RootName::from_bytes([0; 32]),
            ..operands
        };
        assert!(!compared(&zero_root, &position).order());

        let wrong_frame = [
            frame[0],
            FrameRow {
                author: y,
                amount: FrameAmount::from_magnitude(&[8]),
            },
        ];
        let wrong_frame_operands = Operands {
            frame: &wrong_frame,
            ..operands
        };
        let result = compared(&wrong_frame_operands, &position);
        assert_eq!(
            (
                result.order(),
                result.frame(),
                result.authority(),
                result.naming()
            ),
            (true, false, true, true)
        );

        let only_d = [ActWords {
            act: new.id,
            words: &[d],
        }];
        let wrong_words = Operands {
            words: &only_d,
            ..operands
        };
        let result = compared(&wrong_words, &position);
        assert_eq!(
            (
                result.order(),
                result.frame(),
                result.authority(),
                result.naming()
            ),
            (true, true, false, true)
        );
        let empty_words = [ActWords {
            act: new.id,
            words: &[],
        }];
        assert!(
            !compared(
                &Operands {
                    words: &empty_words,
                    ..operands
                },
                &position
            )
            .authority()
        );
        let repeated_words = [ActWords {
            act: new.id,
            words: &[d, e, e],
        }];
        assert!(
            compared(
                &Operands {
                    words: &repeated_words,
                    ..operands
                },
                &position
            )
            .authority()
        );

        let z = ActorName::from_bytes(bytes(3));
        let catalogue = [
            old,
            Act {
                id: ActId::from_bytes(bytes(3)),
                author: z,
            },
        ];
        let alias_openings = [
            openings[0],
            openings[1],
            Opening {
                author: z,
                asset: a,
            },
        ];
        let alias_operands = Operands {
            a: &catalogue,
            openings: &alias_openings,
            ..operands
        };
        let result = compared(&alias_operands, &position);
        assert_eq!(
            (
                result.order(),
                result.frame(),
                result.authority(),
                result.naming()
            ),
            (true, true, true, false)
        );

        let no_new = Operands {
            q: &a_list,
            words: &[],
            ..operands
        };
        assert!(compared(&no_new, &position).authority());
        let substituted_rows = [
            Coordinate::Present(NewRow {
                asset: a,
                gross: GrossAmount::from_magnitude(&[7]),
                sets: &[s],
            }),
            Coordinate::Present(NewRow {
                asset: b,
                gross: GrossAmount::from_magnitude(&[9]),
                sets: &[],
            }),
        ];
        let substituted_position = PositionInput::Proposed {
            rows: &substituted_rows,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(!compared(&operands, &substituted_position).authority());

        // (´verif:rvalues:fold´) The value fold feeds the same comparison boundary.
        let origin_rows = [NewRow {
            asset: a,
            gross: GrossAmount::from_magnitude(&[255; 8]),
            sets: &[s],
        }];
        let (mut fold, _) = FoldState::from_origin(
            &OriginValues {
                word: CommitmentWord::from_bytes([0; 32]),
                new_rows: &origin_rows,
            },
            limits(),
        )
        .unwrap();
        let entry_rows = [NewRow {
            asset: b,
            gross: GrossAmount::from_magnitude(&[9]),
            sets: &[],
        }];
        fold.apply_entry(
            &EntryValues {
                word: CommitmentWord::from_bytes(bytes(1)),
                new_rows: &entry_rows,
                increments: &[Increment {
                    asset: a,
                    amount: GrossAmount::from_magnitude(&[1]),
                }],
                replacements: &[],
            },
            limits(),
        )
        .unwrap();
        let coordinates: Vec<_> = fold
            .rows()
            .map(|(asset, row)| {
                Coordinate::Present(NewRow {
                    asset,
                    gross: row.gross(),
                    sets: row.sets(),
                })
            })
            .collect();
        let exact_frame = [
            FrameRow {
                author: x,
                amount: FrameAmount::from_magnitude(&[1, 0, 0, 0, 0, 0, 0, 0, 0]),
            },
            frame[1],
        ];
        let fold_q = [
            old,
            Act {
                id: new.id,
                author: x,
            },
        ];
        let fold_operands = Operands {
            frame: &exact_frame,
            q: &fold_q,
            ..operands
        };
        let fold_position = PositionInput::Proposed {
            rows: &coordinates,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert_eq!(
            compared(&fold_operands, &fold_position).verdict(),
            Verdict::Holds
        );
        assert!(matches!(fold.row(a), FoldView::Present(_)));
    }

    /// The shared predicate rejects an unfilled slot and a false conjunction, and the result
    /// constructor panics on an unfilled slot. Passing shows that the result check does not
    /// accept everything; it does not show that any predicate is computed correctly.
    /// ´test:unit:result-constructor-rejects-missing-and-false-conjunction´
    #[test]
    fn result_constructor_rejects_missing_and_false_conjunction() {
        // (´verif:rcompare:assertion´) (´inv:oracleread:four-comparisons´)
        assert!(!complete([Some(true), None, Some(true), Some(true)], true));
        assert!(!complete([Some(true); 4], false));
        assert!(
            std::panic::catch_unwind(|| FourChecks::from_slots(
                [Some(true), None, Some(true), Some(true)],
                true
            ))
            .is_err()
        );
    }
}
