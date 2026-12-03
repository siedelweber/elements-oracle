//! Atomic plain-value fold (´def:rvalues:fold-state´) (´alg:rvalues:fold´).

use std::collections::BTreeMap;

use oracle_reading_types::{
    CommitmentWord, EntryValues, GrossAmount, Increment, KeySetName, NewRow, OriginValues,
    Replacement, TokenAsset,
};

use crate::amount::{self, AmountOwned};
use crate::budget::{Exhausted, MembershipBudget, MembershipCeilings, MembershipUsage};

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
    resident_bytes: usize,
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
    Unable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FoldFault {
    pub kind: FoldFaultKind,
    pub usage: MembershipUsage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Applied {
    pub usage: MembershipUsage,
}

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

fn row_charge(amount: usize, sets: usize) -> Result<usize, Exhausted> {
    // A build-specific bound (´cav:rvalues:allocation´): the pair size is this build's, and the
    // node shape is assumed from the standard library's BTreeMap, at most 11 pairs and 12 child
    // links per node. Sixteen pairs plus 512 bytes per row cover a node holding one row, split
    // nodes and per-allocation headers in aggregate; Vec capacities are charged separately.
    // A toolchain with larger nodes, or an allocator with larger headers, needs a new bound.
    let node = core::mem::size_of::<(TokenAsset, FoldRow)>()
        .checked_mul(16)
        .and_then(|n| n.checked_add(512))
        .ok_or(Exhausted)?;
    node.checked_add(amount)
        .and_then(|n| n.checked_add(sets.checked_mul(32)?))
        .ok_or(Exhausted)
}

fn scan_rows(rows: &[NewRow<'_>], budget: &mut MembershipBudget) -> Result<(), FoldFaultKind> {
    let mut previous = None;
    for row in rows {
        let bytes = 32usize
            .checked_add(row.gross.amount().magnitude().len())
            .and_then(|n| n.checked_add(row.sets.len().checked_mul(32)?))
            .ok_or(FoldFaultKind::Unable)?;
        // The work covers this scan and the later copy of the set list into the fold.
        let work = bytes
            .checked_add(1)
            .and_then(|n| n.checked_add(row.sets.len().checked_mul(32)?))
            .ok_or(FoldFaultKind::Unable)?;
        budget
            .charge_input_work(bytes, work)
            .map_err(|_| FoldFaultKind::Unable)?;
        if !ordered_sets(row.sets) {
            return Err(FoldFaultKind::Refused(RefusedChange::SetOrder));
        }
        if previous.is_some_and(|p| !display_less(&p, &row.asset)) {
            return Err(FoldFaultKind::Refused(RefusedChange::Order));
        }
        previous = Some(row.asset);
    }
    Ok(())
}

fn scan_increments(
    rows: &[Increment<'_>],
    budget: &mut MembershipBudget,
) -> Result<(), FoldFaultKind> {
    for (index, row) in rows.iter().enumerate() {
        let bytes = 32usize
            .checked_add(row.amount.amount().magnitude().len())
            .ok_or(FoldFaultKind::Unable)?;
        budget
            .charge_input_work(bytes, bytes.checked_add(1).ok_or(FoldFaultKind::Unable)?)
            .map_err(|_| FoldFaultKind::Unable)?;
        budget
            .work(index.checked_mul(33).ok_or(FoldFaultKind::Unable)?)
            .map_err(|_| FoldFaultKind::Unable)?;
        if rows[..index].iter().any(|prior| prior.asset == row.asset) {
            return Err(FoldFaultKind::Refused(RefusedChange::DuplicateChange));
        }
        if amount::is_zero(row.amount.amount(), budget).map_err(|_| FoldFaultKind::Unable)? {
            return Err(FoldFaultKind::Refused(RefusedChange::ZeroIncrement));
        }
    }
    Ok(())
}

fn scan_replacements(
    rows: &[Replacement<'_>],
    budget: &mut MembershipBudget,
) -> Result<(), FoldFaultKind> {
    for (index, row) in rows.iter().enumerate() {
        let bytes = 32usize
            .checked_add(
                row.sets
                    .len()
                    .checked_mul(32)
                    .ok_or(FoldFaultKind::Unable)?,
            )
            .ok_or(FoldFaultKind::Unable)?;
        // The work covers this scan and the later copy of the replacement list into the fold.
        let work = bytes
            .checked_add(1)
            .and_then(|n| n.checked_add(row.sets.len().checked_mul(32)?))
            .ok_or(FoldFaultKind::Unable)?;
        budget
            .charge_input_work(bytes, work)
            .map_err(|_| FoldFaultKind::Unable)?;
        if !ordered_sets(row.sets) {
            return Err(FoldFaultKind::Refused(RefusedChange::SetOrder));
        }
        budget
            .work(index.checked_mul(33).ok_or(FoldFaultKind::Unable)?)
            .map_err(|_| FoldFaultKind::Unable)?;
        if rows[..index].iter().any(|prior| prior.asset == row.asset) {
            return Err(FoldFaultKind::Refused(RefusedChange::DuplicateChange));
        }
    }
    Ok(())
}

fn fail(kind: FoldFaultKind, budget: &MembershipBudget) -> FoldFault {
    FoldFault {
        kind,
        usage: budget.usage(),
    }
}

fn patch_fail(budget: &mut MembershipBudget, temporary: usize, resident: usize) -> FoldFault {
    budget.release_temp(temporary);
    budget.release_resident(resident);
    fail(FoldFaultKind::Unable, budget)
}

impl FoldState {
    pub fn from_origin(
        origin: &OriginValues<'_>,
        limits: MembershipCeilings,
    ) -> Result<(Self, MembershipUsage), FoldFault> {
        // (´sig:rvalues:fold´) (´pre:rvalues:fold´)
        let mut budget = MembershipBudget::new(limits);
        budget
            .charge_input_work(32, 32)
            .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        if !is_zero_word(origin.word) {
            return Err(fail(FoldFaultKind::Refused(RefusedChange::Word), &budget));
        }
        if origin.new_rows.is_empty() {
            return Err(fail(
                FoldFaultKind::Refused(RefusedChange::EmptyOrigin),
                &budget,
            ));
        }
        scan_rows(origin.new_rows, &mut budget).map_err(|kind| fail(kind, &budget))?;
        for index in 0..origin.new_rows.len() {
            budget
                .ordered(index, 32, core::mem::size_of::<(TokenAsset, FoldRow)>())
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        }
        let mut charge = 0usize;
        for row in origin.new_rows {
            charge = charge
                .checked_add(
                    row_charge(row.gross.amount().magnitude().len(), row.sets.len())
                        .map_err(|_| fail(FoldFaultKind::Unable, &budget))?,
                )
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        }
        budget
            .reserve_resident(charge)
            .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        let mut rows = BTreeMap::new();
        for row in origin.new_rows {
            let gross = AmountOwned::from_ref(row.gross.amount(), &mut budget).map_err(|_| {
                budget.release_resident(charge);
                fail(FoldFaultKind::Unable, &budget)
            })?;
            rows.insert(
                row.asset,
                FoldRow {
                    gross,
                    sets: row.sets.to_vec(),
                },
            );
        }
        let usage = budget.usage();
        Ok((
            Self {
                rows,
                word: origin.word,
                resident_bytes: charge,
            },
            usage,
        ))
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

    pub fn apply_entry(
        &mut self,
        entry: &EntryValues<'_>,
        limits: MembershipCeilings,
    ) -> Result<Applied, FoldFault> {
        // (´sig:rvalues:fold´) (´alg:rvalues:fold´)
        let mut budget = MembershipBudget::new(limits);
        budget
            .baseline_resident(self.resident_bytes)
            .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        budget
            .charge_input_work(32, 32)
            .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        if is_zero_word(entry.word) {
            return Err(fail(FoldFaultKind::Refused(RefusedChange::Word), &budget));
        }
        scan_rows(entry.new_rows, &mut budget).map_err(|kind| fail(kind, &budget))?;
        scan_increments(entry.increments, &mut budget).map_err(|kind| fail(kind, &budget))?;
        scan_replacements(entry.replacements, &mut budget).map_err(|kind| fail(kind, &budget))?;
        for row in entry.new_rows {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            if self.rows.contains_key(&row.asset) {
                return Err(fail(
                    FoldFaultKind::Refused(RefusedChange::NewAlreadyPresent),
                    &budget,
                ));
            }
            let overlap_work = entry
                .increments
                .len()
                .checked_add(entry.replacements.len())
                .and_then(|n| n.checked_mul(33))
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            budget
                .work(overlap_work)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            if entry
                .increments
                .iter()
                .any(|change| change.asset == row.asset)
                || entry
                    .replacements
                    .iter()
                    .any(|change| change.asset == row.asset)
            {
                return Err(fail(
                    FoldFaultKind::Refused(RefusedChange::NewOverlapsOldChange),
                    &budget,
                ));
            }
        }
        for row in entry.increments {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            if !self.rows.contains_key(&row.asset) {
                return Err(fail(
                    FoldFaultKind::Refused(RefusedChange::MissingOldAsset),
                    &budget,
                ));
            }
        }
        for row in entry.replacements {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            budget
                .work(
                    row.sets
                        .len()
                        .checked_mul(32)
                        .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?,
                )
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            match self.rows.get(&row.asset) {
                None => {
                    return Err(fail(
                        FoldFaultKind::Refused(RefusedChange::MissingOldAsset),
                        &budget,
                    ));
                }
                Some(old) if old.sets == row.sets => {
                    return Err(fail(
                        FoldFaultKind::Refused(RefusedChange::UnchangedReplacement),
                        &budget,
                    ));
                }
                _ => {}
            }
        }

        let mut patch_bytes = 0usize;
        let mut growth = 0usize;
        let mut release = 0usize;
        for row in entry.new_rows {
            let charge = row_charge(row.gross.amount().magnitude().len(), row.sets.len())
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            patch_bytes = patch_bytes
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            growth = growth
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        }
        for row in entry.increments {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            let old = &self.rows[&row.asset];
            release = release
                .checked_add(old.gross.capacity())
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            let charge = old
                .gross
                .as_ref()
                .magnitude()
                .len()
                .max(row.amount.amount().magnitude().len())
                .checked_add(1)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            patch_bytes = patch_bytes
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            growth = growth
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        }
        for row in entry.replacements {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
            let old = &self.rows[&row.asset];
            release = release
                .checked_add(
                    old.sets
                        .capacity()
                        .checked_mul(32)
                        .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?,
                )
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            let charge = row
                .sets
                .len()
                .checked_mul(32)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            patch_bytes = patch_bytes
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
            growth = growth
                .checked_add(charge)
                .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        }
        let patch_header = entry
            .new_rows
            .len()
            .checked_mul(core::mem::size_of::<NewPatch>())
            .and_then(|n| {
                n.checked_add(
                    entry
                        .increments
                        .len()
                        .checked_mul(core::mem::size_of::<IncrementPatch>())?,
                )
            })
            .and_then(|n| {
                n.checked_add(
                    entry
                        .replacements
                        .len()
                        .checked_mul(core::mem::size_of::<ReplacementPatch>())?,
                )
            })
            .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        patch_bytes = patch_bytes
            .checked_add(patch_header)
            .ok_or_else(|| fail(FoldFaultKind::Unable, &budget))?;
        budget
            .reserve_temp(patch_bytes)
            .map_err(|_| fail(FoldFaultKind::Unable, &budget))?;
        budget.reserve_resident(growth).map_err(|_| {
            budget.release_temp(patch_bytes);
            fail(FoldFaultKind::Unable, &budget)
        })?;

        let mut new_rows = Vec::with_capacity(entry.new_rows.len());
        for row in entry.new_rows {
            let gross = AmountOwned::from_ref(row.gross.amount(), &mut budget)
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
            new_rows.push(NewPatch {
                asset: row.asset,
                row: FoldRow {
                    gross,
                    sets: row.sets.to_vec(),
                },
            });
        }
        let mut increments = Vec::with_capacity(entry.increments.len());
        for row in entry.increments {
            budget
                .ordered(self.rows.len(), 32, 0)
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
            let old = &self.rows[&row.asset];
            let amount = amount::add(old.gross.as_ref(), row.amount.amount(), &mut budget)
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
            increments.push(IncrementPatch {
                asset: row.asset,
                amount,
            });
        }
        let mut replacements = Vec::with_capacity(entry.replacements.len());
        for row in entry.replacements {
            replacements.push(ReplacementPatch {
                asset: row.asset,
                sets: row.sets.to_vec(),
            });
        }

        let mut installed = self.rows.len();
        for _ in entry.new_rows {
            budget
                .ordered(installed, 32, core::mem::size_of::<(TokenAsset, FoldRow)>())
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
            installed = installed
                .checked_add(1)
                .ok_or_else(|| patch_fail(&mut budget, patch_bytes, growth))?;
        }
        for _ in entry.increments {
            budget
                .ordered(installed, 32, 0)
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
        }
        for _ in entry.replacements {
            budget
                .ordered(installed, 32, 0)
                .map_err(|_| patch_fail(&mut budget, patch_bytes, growth))?;
        }

        // All refusal and allowance checks are complete before the first mutation (´req:oracleanswers:atomic-fold´).
        for patch in new_rows {
            self.rows.insert(patch.asset, patch.row);
        }
        for patch in increments {
            self.rows.get_mut(&patch.asset).unwrap().gross = patch.amount;
        }
        for patch in replacements {
            self.rows.get_mut(&patch.asset).unwrap().sets = patch.sets;
        }
        self.word = entry.word;
        self.resident_bytes = self.resident_bytes + growth - release;
        budget.release_resident(release);
        budget.release_temp(patch_bytes);
        Ok(Applied {
            usage: budget.usage(),
        })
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

    fn limits() -> MembershipCeilings {
        MembershipCeilings {
            input_bytes: 100_000,
            work_units: 100_000,
            temporary_bytes: 100_000,
            resident_bytes: 100_000,
            output_bytes: 0,
        }
    }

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
        let (mut fold, _) = FoldState::from_origin(
            &OriginValues {
                word: word(0),
                new_rows: &original,
            },
            limits(),
        )
        .unwrap();
        let next = [NewRow {
            asset: asset(2),
            gross: GrossAmount::from_magnitude(&[9]),
            sets: &[],
        }];
        fold.apply_entry(
            &EntryValues {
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
            },
            limits(),
        )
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
        let Outcome::Compared(checks) = read(&operands, &position, &(), limits()).outcome else {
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
        let fault = fold.apply_entry(
            &EntryValues {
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
            },
            limits(),
        );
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
        fold.apply_entry(
            &EntryValues {
                word: word(3),
                new_rows: &[],
                increments: &[],
                replacements: &[],
            },
            limits(),
        )
        .unwrap();
        assert_eq!(fold.word(), word(3));
    }
}
