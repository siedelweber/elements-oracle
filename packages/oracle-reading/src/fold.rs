//! Atomic plain-value fold (´def:rvalues:fold-state´) (´alg:rvalues:fold´).

use std::collections::BTreeMap;

use oracle_reading_types::{
    CommitmentWord, EntryValues, GrossAmount, Increment, KeySetName, NewRow, OriginValues,
    Replacement, TokenAsset,
};

use crate::amount::{self, AmountOwned};
use crate::storage::{copy_slice, reserve_exact};

#[derive(Clone, Debug)]
pub struct FoldRow {
    gross: AmountOwned,
    sets: Vec<KeySetName>,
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
    rows: BTreeMap<TokenAsset, FoldRow>,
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

fn scan_increments(rows: &[Increment<'_>]) -> Result<(), FoldFault> {
    for (index, row) in rows.iter().enumerate() {
        if rows[..index].iter().any(|prior| prior.asset == row.asset) {
            return Err(refused(RefusedChange::DuplicateChange));
        }
        if amount::is_zero(row.amount.amount()) {
            return Err(refused(RefusedChange::ZeroIncrement));
        }
    }
    Ok(())
}

fn scan_replacements(rows: &[Replacement<'_>]) -> Result<(), FoldFault> {
    for (index, row) in rows.iter().enumerate() {
        if !ordered_sets(row.sets) {
            return Err(refused(RefusedChange::SetOrder));
        }
        if rows[..index].iter().any(|prior| prior.asset == row.asset) {
            return Err(refused(RefusedChange::DuplicateChange));
        }
    }
    Ok(())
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
        let mut rows = BTreeMap::new();
        for row in origin.new_rows {
            rows.insert(
                row.asset,
                FoldRow {
                    gross: AmountOwned::from_ref(row.gross.amount()),
                    sets: copy_slice(row.sets),
                },
            );
        }
        Ok(Self {
            rows,
            word: origin.word,
        })
    }

    pub const fn word(&self) -> CommitmentWord {
        self.word
    }

    pub fn row(&self, asset: TokenAsset) -> FoldView<'_> {
        match self.rows.get(&asset) {
            Some(row) => FoldView::Present(row),
            None => FoldView::Absent(asset),
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = (TokenAsset, &FoldRow)> {
        self.rows.iter().map(|(asset, row)| (*asset, row))
    }

    pub fn apply_entry(&mut self, entry: &EntryValues<'_>) -> Result<Applied, FoldFault> {
        // (´sig:rvalues:fold´) (´alg:rvalues:fold´)
        if is_zero_word(entry.word) {
            return Err(refused(RefusedChange::Word));
        }
        scan_rows(entry.new_rows)?;
        scan_increments(entry.increments)?;
        scan_replacements(entry.replacements)?;
        for row in entry.new_rows {
            if self.rows.contains_key(&row.asset) {
                return Err(refused(RefusedChange::NewAlreadyPresent));
            }
            if entry
                .increments
                .iter()
                .any(|change| change.asset == row.asset)
                || entry
                    .replacements
                    .iter()
                    .any(|change| change.asset == row.asset)
            {
                return Err(refused(RefusedChange::NewOverlapsOldChange));
            }
        }
        for row in entry.increments {
            if !self.rows.contains_key(&row.asset) {
                return Err(refused(RefusedChange::MissingOldAsset));
            }
        }
        for row in entry.replacements {
            match self.rows.get(&row.asset) {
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
        let mut increments = Vec::new();
        reserve_exact(&mut increments, entry.increments.len());
        for row in entry.increments {
            let old = &self.rows[&row.asset];
            increments.push(IncrementPatch {
                asset: row.asset,
                amount: amount::add(old.gross.as_ref(), row.amount.amount()),
            });
        }
        let mut replacements = Vec::new();
        reserve_exact(&mut replacements, entry.replacements.len());
        for row in entry.replacements {
            replacements.push(ReplacementPatch {
                asset: row.asset,
                sets: copy_slice(row.sets),
            });
        }

        // (´req:oracleanswers:atomic-fold´) No semantic refusal remains after the first mutation.
        // Ordered-map insertion still has the unresolved allocation path in (´cav:rvalues:allocation´).
        for patch in new_rows {
            self.rows.insert(patch.asset, patch.row);
        }
        for patch in increments {
            self.rows
                .get_mut(&patch.asset)
                .expect("validated old asset")
                .gross = patch.amount;
        }
        for patch in replacements {
            self.rows
                .get_mut(&patch.asset)
                .expect("validated old asset")
                .sets = patch.sets;
        }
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
    }
}
