//! Four comparisons over one prepared subject (´sig:rcompare:compare´).

use core::cmp::Ordering;

use oracle_reading_types::{
    ActorName, CommitmentWord, Operands, PositionInput, RootName, TokenAsset,
};

use crate::amount;
use crate::membership;
use crate::preparation::{PreparationFault, Prepared, RefusedOperand, UnableNeed, prepare};
use crate::storage::reserve_exact;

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

    fn from_results(order: bool, frame: bool, authority: bool, naming: bool) -> Self {
        // (´conv:rcompare:assertions´) The verdict is derived from completed results.
        Self {
            order,
            frame,
            authority,
            naming,
            verdict: if order && frame && authority && naming {
                Verdict::Holds
            } else {
                Verdict::Fails
            },
        }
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
}

fn order(word: CommitmentWord, root: RootName) -> bool {
    root.as_bytes().iter().any(|byte| *byte != 0) && word.as_bytes() == root.as_bytes()
}

fn frame<B>(prepared: &Prepared<'_, '_, B>) -> bool {
    let mut holds = true;
    for row in prepared.operands.frame {
        match prepared.totals.get(&row.target).copied().flatten() {
            Some(selected)
                if amount::compare(row.amount.amount(), selected.amount.amount())
                    == Ordering::Equal => {}
            None if amount::is_zero(row.amount.amount()) => {}
            _ => holds = false,
        }
    }
    holds
}

fn authority<B>(prepared: &mut Prepared<'_, '_, B>) -> bool {
    let mut holds = true;
    for index in 0..prepared.new_acts.len() {
        let act = prepared.new_acts[index];
        let asset = prepared.openings[&act.author];
        if prepared.rows.get(&asset).copied().flatten().is_none() {
            holds = false;
            continue;
        }
        let word_set = &prepared.words[&act.id];
        let mut words = Vec::new();
        reserve_exact(&mut words, word_set.len());
        words.extend(word_set.iter().copied());
        if !words
            .into_iter()
            .any(|word| membership::contains(asset, word, prepared))
        {
            holds = false;
        }
    }
    holds
}

fn naming<B>(prepared: &Prepared<'_, '_, B>) -> bool {
    // (´sig:rcompare:naming´) Build the whole reverse-name batch before comparison.
    let mut authors = Vec::<(TokenAsset, ActorName)>::new();
    reserve_exact(&mut authors, prepared.acts.iter().count());
    let mut holds = true;
    for author in prepared.acts.values().copied() {
        let asset = prepared.openings[&author];
        if prepared.rows.get(&asset).copied().flatten().is_none() {
            holds = false;
        }
        authors.push((asset, author));
    }
    authors.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    for pair in authors.windows(2) {
        if pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1 {
            holds = false;
        }
    }
    holds
}

fn compare<B>(prepared: &mut Prepared<'_, '_, B>) -> FourChecks {
    let order = order(prepared.word, prepared.operands.root);
    let frame = frame(prepared);
    let authority = authority(prepared);
    let naming = naming(prepared);
    FourChecks::from_results(order, frame, authority, naming)
}

pub fn read<'a, 'b, B>(
    operands: &'b Operands<'a>,
    position: &'b PositionInput<'a>,
    basis: &'b B,
) -> Reading<'a, 'b, B> {
    // (´sig:rcompare:read´) (´inv:oracleanswers:grounds´)
    let outcome = match prepare(operands, position, basis) {
        Err(PreparationFault::NoReading) => Outcome::NoReading,
        Err(PreparationFault::Refused(cause)) => Outcome::Refused(cause),
        Err(PreparationFault::Unable(need)) => Outcome::Unable(need),
        Ok(mut prepared) => Outcome::Compared(compare(&mut prepared)),
    };
    Reading {
        operands,
        position,
        basis,
        outcome,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FoldState, FoldView};
    use oracle_reading_types::{
        Act, ActId, ActWords, ActorName, Coordinate, DeclaredWord, EntryValues, FrameAmount,
        FrameRow, GrossAmount, KeySetName, NamedWords, OpaqueTarget, Opening, OriginValues,
        TargetContribution, TargetCoordinate, TargetTotal, TokenAsset, TokenRow,
    };

    fn compared(operands: &Operands<'_>, position: &PositionInput<'_>) -> FourChecks {
        match read(operands, position, &()).outcome {
            Outcome::Compared(checks) => checks,
            other => panic!("expected a complete comparison, got {other:?}"),
        }
    }

    fn bytes(last: u8) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[31] = last;
        bytes
    }

    /// ´test:unit:four-predicates-change-independently´
    #[test]
    fn four_predicates_change_independently() {
        // (´verif:rcompare:predicates´)
        let a = TokenAsset::from_bytes(bytes(1));
        let b = TokenAsset::from_bytes(bytes(2));
        let t1 = OpaqueTarget::from_bytes(core::array::from_fn(|i| i as u8));
        let t2 = OpaqueTarget::from_bytes(core::array::from_fn(|i| 255 - i as u8));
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
                target: t1,
                amount: FrameAmount::from_magnitude(&[7]),
            },
            FrameRow {
                target: t2,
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
            Coordinate::Present(TokenRow {
                asset: a,
                sets: &[],
            }),
            Coordinate::Present(TokenRow {
                asset: b,
                sets: &[s],
            }),
        ];
        let sets = [NamedWords {
            name: s,
            words: &[e],
        }];
        let totals = [
            TargetCoordinate::Present(TargetTotal {
                target: t1,
                amount: GrossAmount::from_magnitude(&[7]),
            }),
            TargetCoordinate::Present(TargetTotal {
                target: t2,
                amount: GrossAmount::from_magnitude(&[9]),
            }),
        ];
        let position = PositionInput::Proposed {
            totals: &totals,
            rows: &rows,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        // (´verif:rcompare:assertion´) The public call retains each result and its verdict.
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
        assert_eq!(result.verdict(), Verdict::Fails);
        let zero_root = Operands {
            root: RootName::from_bytes([0; 32]),
            ..operands
        };
        assert!(!compared(&zero_root, &position).order());

        let wrong_frame = [
            frame[0],
            FrameRow {
                target: t2,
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
        assert_eq!(result.verdict(), Verdict::Fails);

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
        assert_eq!(result.verdict(), Verdict::Fails);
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
        assert_eq!(result.verdict(), Verdict::Fails);

        // (´verif:rcompare:predicates´) One author may own several acts; an unused opening is outside naming.
        let repeated_author_acts = [
            old,
            Act {
                id: ActId::from_bytes(bytes(4)),
                author: x,
            },
        ];
        let same_author = Operands {
            a: &repeated_author_acts,
            openings: &alias_openings,
            ..operands
        };
        assert!(compared(&same_author, &position).naming());

        // (´verif:rcompare:membership´) Authority reaches several run levels and reuses a question.
        let last_word = DeclaredWord::from_bytes(bytes(9));
        let many_words: [_; 9] =
            core::array::from_fn(|i| DeclaredWord::from_bytes(bytes(i as u8 + 1)));
        let another_new = Act {
            id: ActId::from_bytes(bytes(5)),
            author: y,
        };
        let many_acts = [old, new, another_new];
        let many_word_rows = [
            ActWords {
                act: new.id,
                words: &many_words,
            },
            ActWords {
                act: another_new.id,
                words: &[last_word],
            },
        ];
        let many_operands = Operands {
            q: &many_acts,
            words: &many_word_rows,
            ..operands
        };
        let many_sets = [NamedWords {
            name: s,
            words: &[last_word],
        }];
        let many_position = PositionInput::Proposed {
            totals: &totals,
            rows: &rows,
            sets: &many_sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(compared(&many_operands, &many_position).authority());

        let no_new = Operands {
            q: &a_list,
            words: &[],
            ..operands
        };
        assert!(compared(&no_new, &position).authority());
        let substituted_rows = [
            Coordinate::Present(TokenRow {
                asset: a,
                sets: &[s],
            }),
            Coordinate::Present(TokenRow {
                asset: b,
                sets: &[],
            }),
        ];
        let substituted_position = PositionInput::Proposed {
            totals: &totals,
            rows: &substituted_rows,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(!compared(&operands, &substituted_position).authority());

        // (´verif:rvalues:fold´) The value fold feeds the same comparison boundary.
        let origin_rows = [TokenRow {
            asset: a,
            sets: &[s],
        }];
        let mut fold = FoldState::from_origin(&OriginValues {
            word: CommitmentWord::from_bytes([0; 32]),
            totals: &[TargetTotal {
                target: t1,
                amount: GrossAmount::from_magnitude(&[255; 8]),
            }],
            tokens: &origin_rows,
        })
        .unwrap();
        let entry_rows = [TokenRow {
            asset: b,
            sets: &[],
        }];
        fold.apply_entry(&EntryValues {
            word: CommitmentWord::from_bytes(bytes(1)),
            new_tokens: &entry_rows,
            contributions: &[
                TargetContribution {
                    target: t1,
                    amount: GrossAmount::from_magnitude(&[1]),
                },
                TargetContribution {
                    target: t2,
                    amount: GrossAmount::from_magnitude(&[9]),
                },
            ],
            replacements: &[],
        })
        .unwrap();
        let coordinates: Vec<_> = fold
            .rows()
            .map(|(asset, row)| {
                Coordinate::Present(TokenRow {
                    asset,
                    sets: row.sets(),
                })
            })
            .collect();
        let folded_totals: Vec<_> = fold
            .totals()
            .map(|(target, amount)| TargetCoordinate::Present(TargetTotal { target, amount }))
            .collect();
        let exact_frame = [
            FrameRow {
                target: t1,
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
            totals: &folded_totals,
            rows: &coordinates,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert_eq!(
            compared(&fold_operands, &fold_position).verdict(),
            Verdict::Holds
        );
        assert!(matches!(fold.row(a), FoldView::Present(_)));
        drop(coordinates);
        drop(folded_totals);
        // (´verif:rcompare:predicates´) Frame reads cumulative nine, not the current included zero.
        fold.apply_entry(&EntryValues {
            word: CommitmentWord::from_bytes(bytes(2)),
            new_tokens: &[],
            contributions: &[TargetContribution {
                target: t2,
                amount: GrossAmount::from_magnitude(&[0]),
            }],
            replacements: &[],
        })
        .unwrap();
        assert!(
            matches!(fold.included_total(t2), crate::fold::TotalView::Present(value) if amount::is_zero(value.amount()))
        );
        let latest_totals: Vec<_> = fold
            .totals()
            .map(|(target, amount)| TargetCoordinate::Present(TargetTotal { target, amount }))
            .collect();
        let latest_coordinates: Vec<_> = fold
            .rows()
            .map(|(asset, row)| {
                Coordinate::Present(TokenRow {
                    asset,
                    sets: row.sets(),
                })
            })
            .collect();
        let latest_position = PositionInput::Proposed {
            totals: &latest_totals,
            rows: &latest_coordinates,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(bytes(2)),
        };
        assert!(compared(&fold_operands, &latest_position).frame());
    }

    /// ´test:unit:reading-reservation-panic-returns-no-answer´
    #[test]
    fn reading_reservation_panic_returns_no_answer() {
        // (´verif:rvalues:resources´)
        let asset = TokenAsset::from_bytes(bytes(1));
        let author = ActorName::from_bytes(bytes(1));
        let act = Act {
            id: ActId::from_bytes(bytes(1)),
            author,
        };
        let openings = [Opening { author, asset }];
        let words = [ActWords {
            act: act.id,
            words: &[],
        }];
        let operands = Operands {
            root: RootName::from_bytes(bytes(1)),
            frame: &[],
            q: &[act],
            a: &[],
            openings: &openings,
            words: &words,
        };
        let rows = [Coordinate::Present(TokenRow { asset, sets: &[] })];
        let totals = [];
        let position = PositionInput::Proposed {
            totals: &totals,
            rows: &rows,
            sets: &[],
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        crate::storage::fail_after(Some(0));
        let failed = std::panic::catch_unwind(|| read(&operands, &position, &()));
        crate::storage::fail_after(None);
        let panic = failed.expect_err("reservation failure must panic");
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );

        // (´verif:rvalues:resources´) All nine authority questions are false,
        // so the eighth must merge three runs and grow the run directory.
        let many_words: [_; 9] =
            core::array::from_fn(|index| DeclaredWord::from_bytes(bytes(index as u8 + 1)));
        let word_rows = [ActWords {
            act: act.id,
            words: &many_words,
        }];
        let many_operands = Operands {
            words: &word_rows,
            ..operands
        };
        let name = KeySetName::from_bytes(bytes(1));
        let named = [NamedWords {
            name,
            words: &[many_words[8]],
        }];
        let many_position = PositionInput::Proposed {
            totals: &totals,
            rows: &rows,
            sets: &named,
            proposed_word: CommitmentWord::from_bytes(bytes(1)),
        };
        assert!(matches!(
            read(&many_operands, &many_position, &()).outcome,
            Outcome::Compared(checks) if !checks.authority()
        ));
        // (´verif:rvalues:resources´) The read's whole reservation count is pinned, so any
        // change fails loudly before the memo failure positions can drift.
        let mut first_success = None;
        for allowed in 0..=64 {
            crate::storage::fail_after(Some(allowed));
            let attempt = std::panic::catch_unwind(|| read(&many_operands, &many_position, &()));
            crate::storage::fail_after(None);
            match attempt {
                Ok(answer) => {
                    assert!(matches!(answer.outcome, Outcome::Compared(_)));
                    first_success = Some(allowed);
                    break;
                }
                Err(panic) => assert_eq!(
                    panic.downcast_ref::<&str>(),
                    Some(&"unable to allocate more memory")
                ),
            }
        }
        assert_eq!(
            first_success,
            Some(42),
            "reservation count changed; re-derive the third run merge and run directory"
        );
        let total_reservations = first_success.expect("reservation count established");
        // After the eighth question's third run merge and run directory come only the
        // ninth question's carry and the naming batch.
        for (reservation, route) in [
            (total_reservations - 4, "run merge"),
            (total_reservations - 3, "run directory"),
        ] {
            crate::storage::fail_after(Some(reservation));
            let failed = std::panic::catch_unwind(|| read(&many_operands, &many_position, &()));
            crate::storage::fail_after(None);
            assert_eq!(
                failed.expect_err(route).downcast_ref::<&str>(),
                Some(&"unable to allocate more memory")
            );
        }
        // (´verif:rvalues:resources´) A later index reservation fails after earlier phases complete.
        crate::storage::fail_after(Some(10));
        let failed = std::panic::catch_unwind(|| read(&operands, &position, &()));
        crate::storage::fail_after(None);
        assert_eq!(
            failed
                .expect_err("later index reservation must panic")
                .downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
    }
}
