//! Atomic plain-value fold (´def:rvalues:fold-state´) (´alg:rvalues:fold´).

use oracle_reading_types::{
    CommitmentWord, EntryValues, GrossAmount, Increment, KeySetName, NewRow, OriginValues,
    Replacement, TokenAsset,
};

use crate::amount::{self, AmountOwned};
use crate::storage::{copy_slice, reserve_exact};

#[derive(Debug)]
pub struct FoldRow {
    gross: AmountOwned,
    sets: Vec<KeySetName>,
}

impl Clone for FoldRow {
    fn clone(&self) -> Self {
        // (´alg:rvalues:fold´) Both nested values take fallible destination reservations.
        Self {
            gross: self.gross.clone(),
            sets: copy_slice(&self.sets),
        }
    }
}

impl FoldRow {
    pub fn gross(&self) -> GrossAmount<'_> {
        GrossAmount::from_magnitude(self.gross.as_ref().magnitude())
    }

    pub fn sets(&self) -> &[KeySetName] {
        &self.sets
    }
}

#[derive(Debug)]
pub struct FoldState {
    rows: Vec<(TokenAsset, FoldRow)>,
    word: CommitmentWord,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusedChange {
    Word,
    EmptyOrigin,
    Order,
    DuplicateChange,
    SetOrder,
    NewAlreadyPresent,
    NewOverlapsOldChange,
    MissingOldAsset,
    ZeroIncrement,
    UnchangedReplacement,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FoldFaultKind {
    Refused(RefusedChange),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FoldFault {
    pub kind: FoldFaultKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Applied;

#[derive(Clone, Copy, Debug)]
pub enum FoldView<'a> {
    Present(&'a FoldRow),
    Absent(TokenAsset),
}

struct NewPatch {
    asset: TokenAsset,
    row: FoldRow,
}

struct IncrementPatch {
    asset: TokenAsset,
    amount: AmountOwned,
}

struct ReplacementPatch {
    asset: TokenAsset,
    sets: Vec<KeySetName>,
}

struct ChangedPatch {
    asset: TokenAsset,
    amount: Option<AmountOwned>,
    sets: Option<Vec<KeySetName>>,
}

fn refused(reason: RefusedChange) -> FoldFault {
    FoldFault {
        kind: FoldFaultKind::Refused(reason),
    }
}

fn is_zero_word(word: CommitmentWord) -> bool {
    word.as_bytes().iter().all(|byte| *byte == 0)
}

fn display_less(a: &TokenAsset, b: &TokenAsset) -> bool {
    a.as_bytes()
        .iter()
        .rev()
        .cmp(b.as_bytes().iter().rev())
        .is_lt()
}

fn ordered_sets(sets: &[KeySetName]) -> bool {
    sets.windows(2).all(|pair| pair[0] < pair[1])
}

fn scan_rows(rows: &[NewRow<'_>]) -> Result<(), FoldFault> {
    let mut previous = None;
    for row in rows {
        if !ordered_sets(row.sets) {
            return Err(refused(RefusedChange::SetOrder));
        }
        if previous.is_some_and(|p| !display_less(&p, &row.asset)) {
            return Err(refused(RefusedChange::Order));
        }
        previous = Some(row.asset);
    }
    Ok(())
}

fn first_repeat(positions: &mut [(TokenAsset, usize)]) -> Option<usize> {
    // (´alg:rvalues:fold´) Group by raw key, but select the earliest repeated source position.
    positions.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    positions
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1].1)
        .min()
}

fn scan_increments(rows: &[Increment<'_>]) -> Result<(), FoldFault> {
    let mut positions = Vec::new();
    reserve_exact(&mut positions, rows.len());
    let mut zero = None;
    for (index, row) in rows.iter().enumerate() {
        positions.push((row.asset, index));
        if amount::is_zero(row.amount.amount()) {
            zero = Some(index);
            break;
        }
    }
    let duplicate = first_repeat(&mut positions);
    match (duplicate, zero) {
        (Some(repeat), Some(zero)) if repeat <= zero => {
            Err(refused(RefusedChange::DuplicateChange))
        }
        (_, Some(_)) => Err(refused(RefusedChange::ZeroIncrement)),
        (Some(_), None) => Err(refused(RefusedChange::DuplicateChange)),
        (None, None) => Ok(()),
    }
}

fn scan_replacements(rows: &[Replacement<'_>]) -> Result<(), FoldFault> {
    let mut positions = Vec::new();
    reserve_exact(&mut positions, rows.len());
    let mut invalid = None;
    for (index, row) in rows.iter().enumerate() {
        if !ordered_sets(row.sets) {
            invalid = Some(index);
            break;
        }
        positions.push((row.asset, index));
    }
    let duplicate = first_repeat(&mut positions);
    match (duplicate, invalid) {
        (Some(repeat), Some(invalid)) if repeat < invalid => {
            Err(refused(RefusedChange::DuplicateChange))
        }
        (_, Some(_)) => Err(refused(RefusedChange::SetOrder)),
        (Some(_), None) => Err(refused(RefusedChange::DuplicateChange)),
        (None, None) => Ok(()),
    }
}

impl FoldState {
    pub fn from_origin(origin: &OriginValues<'_>) -> Result<Self, FoldFault> {
        // (´sig:rvalues:fold´) (´pre:rvalues:fold´)
        if !is_zero_word(origin.word) {
            return Err(refused(RefusedChange::Word));
        }
        if origin.new_rows.is_empty() {
            return Err(refused(RefusedChange::EmptyOrigin));
        }
        scan_rows(origin.new_rows)?;
        let mut rows = Vec::new();
        reserve_exact(&mut rows, origin.new_rows.len());
        for row in origin.new_rows {
            rows.push((
                row.asset,
                FoldRow {
                    gross: AmountOwned::from_ref(row.gross.amount()),
                    sets: copy_slice(row.sets),
                },
            ));
        }
        // (´def:rvalues:fold-state´) Display order was checked before raw-order normalization.
        rows.sort_unstable_by_key(|row| row.0);
        Ok(Self {
            rows,
            word: origin.word,
        })
    }

    pub const fn word(&self) -> CommitmentWord {
        self.word
    }

    pub fn row(&self, asset: TokenAsset) -> FoldView<'_> {
        self.row_index(asset)
            .map(|index| FoldView::Present(&self.rows[index].1))
            .unwrap_or(FoldView::Absent(asset))
    }

    pub fn rows(&self) -> impl Iterator<Item = (TokenAsset, &FoldRow)> {
        self.rows.iter().map(|(asset, row)| (*asset, row))
    }

    fn row_index(&self, asset: TokenAsset) -> Option<usize> {
        self.rows.binary_search_by(|(key, _)| key.cmp(&asset)).ok()
    }

    pub fn apply_entry(&mut self, entry: &EntryValues<'_>) -> Result<Applied, FoldFault> {
        // (´sig:rvalues:fold´) (´alg:rvalues:fold´)
        if is_zero_word(entry.word) {
            return Err(refused(RefusedChange::Word));
        }
        scan_rows(entry.new_rows)?;
        scan_increments(entry.increments)?;
        scan_replacements(entry.replacements)?;
        let changed_len = entry
            .increments
            .len()
            .checked_add(entry.replacements.len())
            .unwrap_or_else(|| panic!("unable to allocate more memory"));
        let mut changed_assets = Vec::new();
        reserve_exact(&mut changed_assets, changed_len);
        for row in entry.increments {
            changed_assets.push(row.asset);
        }
        for row in entry.replacements {
            changed_assets.push(row.asset);
        }
        changed_assets.sort_unstable();
        for row in entry.new_rows {
            if self.row_index(row.asset).is_some() {
                return Err(refused(RefusedChange::NewAlreadyPresent));
            }
            if changed_assets.binary_search(&row.asset).is_ok() {
                return Err(refused(RefusedChange::NewOverlapsOldChange));
            }
        }
        for row in entry.increments {
            if self.row_index(row.asset).is_none() {
                return Err(refused(RefusedChange::MissingOldAsset));
            }
        }
        for row in entry.replacements {
            match self.row_index(row.asset).map(|index| &self.rows[index].1) {
                None => return Err(refused(RefusedChange::MissingOldAsset)),
                Some(old) if old.sets == row.sets => {
                    return Err(refused(RefusedChange::UnchangedReplacement));
                }
                _ => {}
            }
        }

        // (´alg:rvalues:fold´) All vector storage is acquired before the first publication.
        let mut new_rows = Vec::new();
        reserve_exact(&mut new_rows, entry.new_rows.len());
        for row in entry.new_rows {
            new_rows.push(NewPatch {
                asset: row.asset,
                row: FoldRow {
                    gross: AmountOwned::from_ref(row.gross.amount()),
                    sets: copy_slice(row.sets),
                },
            });
        }
        new_rows.sort_unstable_by_key(|row| row.asset);
        let mut increments = Vec::new();
        reserve_exact(&mut increments, entry.increments.len());
        for row in entry.increments {
            let old = &self.rows[self.row_index(row.asset).expect("validated old asset")].1;
            increments.push(IncrementPatch {
                asset: row.asset,
                amount: amount::add(old.gross.as_ref(), row.amount.amount()),
            });
        }
        increments.sort_unstable_by_key(|row| row.asset);
        let mut replacements = Vec::new();
        reserve_exact(&mut replacements, entry.replacements.len());
        for row in entry.replacements {
            replacements.push(ReplacementPatch {
                asset: row.asset,
                sets: copy_slice(row.sets),
            });
        }
        replacements.sort_unstable_by_key(|row| row.asset);

        let mut changed = Vec::new();
        reserve_exact(&mut changed, changed_len);
        let mut amounts = increments.into_iter().peekable();
        let mut sets = replacements.into_iter().peekable();
        while amounts.peek().is_some() || sets.peek().is_some() {
            let next_amount = amounts.peek().map(|patch| patch.asset);
            let next_sets = sets.peek().map(|patch| patch.asset);
            let asset = match (next_amount, next_sets) {
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => unreachable!("nonempty patch batch"),
            };
            changed.push(ChangedPatch {
                asset,
                amount: (next_amount == Some(asset)).then(|| amounts.next().unwrap().amount),
                sets: (next_sets == Some(asset)).then(|| sets.next().unwrap().sets),
            });
        }

        // (´alg:rvalues:fold´) The complete destination and every nested copy precede installation.
        let merged_len = self
            .rows
            .len()
            .checked_add(new_rows.len())
            .unwrap_or_else(|| panic!("unable to allocate more memory"));
        let mut merged = Vec::new();
        reserve_exact(&mut merged, merged_len);
        let mut new_rows = new_rows.into_iter().peekable();
        let mut changed = changed.into_iter().peekable();
        for (asset, old) in &self.rows {
            while new_rows.peek().is_some_and(|patch| patch.asset < *asset) {
                let patch = new_rows.next().expect("peeked new row");
                merged.push((patch.asset, patch.row));
            }
            let mut row = old.clone();
            if changed.peek().is_some_and(|patch| patch.asset == *asset) {
                let patch = changed.next().expect("peeked old change");
                if let Some(amount) = patch.amount {
                    row.gross = amount;
                }
                if let Some(sets) = patch.sets {
                    row.sets = sets;
                }
            }
            merged.push((*asset, row));
        }
        for patch in new_rows {
            merged.push((patch.asset, patch.row));
        }
        // (´req:oracleanswers:atomic-fold´) Swapping rows and word requires no allocation.
        self.rows = merged;
        self.word = entry.word;
        Ok(Applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Outcome, Verdict, read};
    use oracle_reading_types::{
        Act, ActId, ActWords, ActorName, Coordinate, DeclaredWord, FrameAmount, FrameRow,
        NamedWords, Opening, Operands, PositionInput, RootName,
    };

    fn asset(last: u8) -> TokenAsset {
        let mut bytes = [0; 32];
        bytes[31] = last;
        TokenAsset::from_bytes(bytes)
    }
    fn set(last: u8) -> KeySetName {
        let mut bytes = [0; 32];
        bytes[31] = last;
        KeySetName::from_bytes(bytes)
    }
    fn word(last: u8) -> CommitmentWord {
        let mut bytes = [0; 32];
        bytes[31] = last;
        CommitmentWord::from_bytes(bytes)
    }

    /// ´test:unit:fold-is-atomic-and-empty-change-advances-word´
    #[test]
    fn fold_is_atomic_and_empty_change_advances_word() {
        // (´verif:rvalues:fold´)
        let original = [NewRow {
            asset: asset(1),
            gross: GrossAmount::from_magnitude(&[255; 8]),
            sets: &[set(1), set(2)],
        }];
        let mut fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            new_rows: &original,
        })
        .unwrap();
        let next = [NewRow {
            asset: asset(2),
            gross: GrossAmount::from_magnitude(&[9]),
            sets: &[],
        }];
        fold.apply_entry(&EntryValues {
            word: word(1),
            new_rows: &next,
            increments: &[Increment {
                asset: asset(1),
                amount: GrossAmount::from_magnitude(&[1]),
            }],
            replacements: &[Replacement {
                asset: asset(1),
                sets: &[set(3)],
            }],
        })
        .unwrap();
        let FoldView::Present(row) = fold.row(asset(1)) else {
            panic!("a must exist")
        };
        assert_eq!(
            row.gross().amount().magnitude(),
            &[1, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(row.sets(), &[set(3)]);
        // (´verif:rvalues:fold´) The exact advanced rows are the comparison operands.
        let x = ActorName::from_bytes({
            let mut bytes = [0; 32];
            bytes[31] = 1;
            bytes
        });
        let y = ActorName::from_bytes({
            let mut bytes = [0; 32];
            bytes[31] = 2;
            bytes
        });
        let d = DeclaredWord::from_bytes({
            let mut bytes = [0; 32];
            bytes[31] = 1;
            bytes
        });
        let e = DeclaredWord::from_bytes({
            let mut bytes = [0; 32];
            bytes[31] = 2;
            bytes
        });
        let act = Act {
            id: ActId::from_bytes({
                let mut bytes = [0; 32];
                bytes[31] = 1;
                bytes
            }),
            author: x,
        };
        let frame = [
            FrameRow {
                author: x,
                amount: FrameAmount::from_magnitude(&[1, 0, 0, 0, 0, 0, 0, 0, 0]),
            },
            FrameRow {
                author: y,
                amount: FrameAmount::from_magnitude(&[9]),
            },
        ];
        let q = [act];
        let openings = [
            Opening {
                author: x,
                asset: asset(1),
            },
            Opening {
                author: y,
                asset: asset(2),
            },
        ];
        let words = [ActWords {
            act: act.id,
            words: &[e],
        }];
        let operands = Operands {
            root: RootName::from_bytes(*word(1).as_bytes()),
            frame: &frame,
            q: &q,
            a: &[],
            openings: &openings,
            words: &words,
        };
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
        let sets = [
            NamedWords {
                name: set(1),
                words: &[d],
            },
            NamedWords {
                name: set(2),
                words: &[e],
            },
            NamedWords {
                name: set(3),
                words: &[d, e],
            },
        ];
        let position = PositionInput::Proposed {
            rows: &coordinates,
            sets: &sets,
            proposed_word: word(1),
        };
        let Outcome::Compared(checks) = read(&operands, &position, &()).outcome else {
            panic!("complete fold fixture")
        };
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
        let fault = fold.apply_entry(&EntryValues {
            word: word(2),
            new_rows: &[NewRow {
                asset: asset(1),
                gross: GrossAmount::from_magnitude(&[1]),
                sets: &[],
            }],
            increments: &[Increment {
                asset: asset(1),
                amount: GrossAmount::from_magnitude(&[1]),
            }],
            replacements: &[],
        });
        assert_eq!(
            fault.map_err(|refusal| refusal.kind),
            Err(FoldFaultKind::Refused(RefusedChange::NewAlreadyPresent))
        );
        let FoldView::Present(row) = fold.row(asset(1)) else {
            panic!("a must remain")
        };
        assert_eq!(
            row.gross().amount().magnitude(),
            &[1, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(row.sets(), &[set(3)]);
        let FoldView::Present(row) = fold.row(asset(2)) else {
            panic!("b must remain")
        };
        assert_eq!(row.gross().amount().magnitude(), &[9]);
        assert!(row.sets().is_empty());
        assert_eq!(fold.word(), word(1));
        fold.apply_entry(&EntryValues {
            word: word(3),
            new_rows: &[],
            increments: &[],
            replacements: &[],
        })
        .unwrap();
        assert_eq!(fold.word(), word(3));

        // (´alg:rvalues:fold´) At a zero increment's position its repeat wins.
        let repeated_zero = [
            Increment {
                asset: asset(1),
                amount: GrossAmount::from_magnitude(&[1]),
            },
            Increment {
                asset: asset(1),
                amount: GrossAmount::from_magnitude(&[0]),
            },
        ];
        assert_eq!(
            fold.apply_entry(&EntryValues {
                word: word(4),
                new_rows: &[],
                increments: &repeated_zero,
                replacements: &[],
            })
            .map_err(|fault| fault.kind),
            Err(FoldFaultKind::Refused(RefusedChange::DuplicateChange))
        );

        // (´alg:rvalues:fold´) A replacement's own set order precedes its repeat.
        let unordered_repeat = [
            Replacement {
                asset: asset(1),
                sets: &[set(1)],
            },
            Replacement {
                asset: asset(1),
                sets: &[set(2), set(1)],
            },
        ];
        assert_eq!(
            fold.apply_entry(&EntryValues {
                word: word(4),
                new_rows: &[],
                increments: &[],
                replacements: &unordered_repeat,
            })
            .map_err(|fault| fault.kind),
            Err(FoldFaultKind::Refused(RefusedChange::SetOrder))
        );

        let early_repeat = [
            unordered_repeat[0],
            Replacement {
                asset: asset(1),
                sets: &[set(2)],
            },
            Replacement {
                asset: asset(2),
                sets: &[set(2), set(1)],
            },
        ];
        assert_eq!(
            fold.apply_entry(&EntryValues {
                word: word(4),
                new_rows: &[],
                increments: &[],
                replacements: &early_repeat,
            })
            .map_err(|fault| fault.kind),
            Err(FoldFaultKind::Refused(RefusedChange::DuplicateChange))
        );
        assert_eq!(fold.word(), word(3));
        assert_eq!(
            fold.rows().map(|(asset, _)| asset).collect::<Vec<_>>(),
            [asset(1), asset(2)]
        );

        // (´verif:rvalues:fold´) Supplied display order is checked, then raw order is lent.
        let display_first = TokenAsset::from_bytes({
            let mut bytes = [0; 32];
            bytes[0] = 1;
            bytes
        });
        let display_second = asset(1);
        let display_rows = [
            NewRow {
                asset: display_first,
                gross: GrossAmount::from_magnitude(&[1]),
                sets: &[],
            },
            NewRow {
                asset: display_second,
                gross: GrossAmount::from_magnitude(&[2]),
                sets: &[],
            },
        ];
        let raw_fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            new_rows: &display_rows,
        })
        .unwrap();
        assert_eq!(
            raw_fold.rows().map(|(asset, _)| asset).collect::<Vec<_>>(),
            [display_second, display_first]
        );
        assert_eq!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                new_rows: &[display_rows[1], display_rows[0]],
            })
            .map(|_| ()),
            Err(refused(RefusedChange::Order))
        );
    }

    /// ´test:unit:fold-reservation-panic-keeps-state´
    #[test]
    fn fold_reservation_panic_keeps_state() {
        // (´verif:rvalues:resources´)
        let origin = [NewRow {
            asset: asset(1),
            gross: GrossAmount::from_magnitude(&[7]),
            sets: &[],
        }];
        let mut fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            new_rows: &origin,
        })
        .unwrap();
        let entry = EntryValues {
            word: word(1),
            new_rows: &[NewRow {
                asset: asset(2),
                gross: GrossAmount::from_magnitude(&[9]),
                sets: &[],
            }],
            increments: &[],
            replacements: &[],
        };
        crate::storage::fail_after(Some(0));
        let failed =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fold.apply_entry(&entry)));
        crate::storage::fail_after(None);
        let panic = failed.expect_err("reservation failure must panic");
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(fold.word(), word(0));
        assert!(matches!(fold.row(asset(2)), FoldView::Absent(_)));
        let FoldView::Present(row) = fold.row(asset(1)) else {
            panic!("origin row remains")
        };
        assert_eq!(row.gross().amount().magnitude(), &[7]);

        // (´verif:rvalues:resources´) Fail a nested copy after the replacement was prepared.
        let second = [NewRow {
            asset: asset(2),
            gross: GrossAmount::from_magnitude(&[3]),
            sets: &[set(1)],
        }];
        fold.apply_entry(&EntryValues {
            word: word(1),
            new_rows: &second,
            increments: &[],
            replacements: &[],
        })
        .unwrap();
        let replacement = EntryValues {
            word: word(2),
            new_rows: &[],
            increments: &[],
            replacements: &[Replacement {
                asset: asset(2),
                sets: &[set(2)],
            }],
        };
        crate::storage::fail_after(Some(10));
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fold.apply_entry(&replacement)
        }));
        crate::storage::fail_after(None);
        assert_eq!(
            failed
                .expect_err("nested reservation must panic")
                .downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(fold.word(), word(1));
        assert_eq!(
            fold.rows().map(|(asset, _)| asset).collect::<Vec<_>>(),
            [asset(1), asset(2)]
        );
        let FoldView::Present(row) = fold.row(asset(2)) else {
            panic!("second row remains")
        };
        assert_eq!(row.gross().amount().magnitude(), &[3]);
        assert_eq!(row.sets(), &[set(1)]);
    }
}
