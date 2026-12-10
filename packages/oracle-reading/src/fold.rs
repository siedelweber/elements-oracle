//! Atomic plain-value fold (´def:rvalues:fold-state´) (´alg:rvalues:fold´).

use oracle_reading_types::{
    CommitmentWord, EntryValues, GrossAmount, KeySetName, OpaqueTarget, OriginValues, Replacement,
    TokenAsset, TokenRow,
};

use crate::amount::{self, AmountOwned};
use crate::storage::{copy_slice, reserve_exact};

#[derive(Debug)]
pub struct FoldRow {
    sets: Vec<KeySetName>,
}

impl Clone for FoldRow {
    fn clone(&self) -> Self {
        // (´alg:rvalues:fold´) The nested set list takes a fallible destination reservation.
        Self {
            sets: copy_slice(&self.sets),
        }
    }
}

impl FoldRow {
    pub fn sets(&self) -> &[KeySetName] {
        &self.sets
    }
}

#[derive(Debug)]
pub struct FoldState {
    totals: Vec<(OpaqueTarget, AmountOwned)>,
    included_totals: Vec<(OpaqueTarget, AmountOwned)>,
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

#[derive(Clone, Copy, Debug)]
pub enum TotalView<'a> {
    Present(GrossAmount<'a>),
    Absent(OpaqueTarget),
}

struct NewPatch {
    asset: TokenAsset,
    row: FoldRow,
}

struct TargetPatch {
    target: OpaqueTarget,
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

fn scan_rows(rows: &[TokenRow<'_>]) -> Result<(), FoldFault> {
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

fn scan_targets<'a>(
    rows: impl ExactSizeIterator<Item = (OpaqueTarget, GrossAmount<'a>)>,
) -> Result<(), FoldFault> {
    let mut positions = Vec::new();
    reserve_exact(&mut positions, rows.len());
    let mut invalid = None;
    let mut previous = None;
    for (index, (target, _value)) in rows.enumerate() {
        positions.push((target, index));
        if previous.is_some_and(|old| old >= target) {
            invalid = Some((index, RefusedChange::Order));
            break;
        }
        previous = Some(target);
    }
    positions.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let duplicate = positions
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1].1)
        .min();
    match (duplicate, invalid) {
        (Some(repeat), Some((failed, _))) if repeat <= failed => {
            Err(refused(RefusedChange::DuplicateChange))
        }
        (_, Some((_, reason))) => Err(refused(reason)),
        (Some(_), None) => Err(refused(RefusedChange::DuplicateChange)),
        (None, None) => Ok(()),
    }
}

fn scan_replacements(rows: &[Replacement<'_>]) -> Result<(), FoldFault> {
    // (´alg:rvalues:fold´) SetOrder, then a same-position repeat, then display-key order.
    let mut positions = Vec::new();
    reserve_exact(&mut positions, rows.len());
    let mut invalid = None;
    let mut previous = None;
    for (index, row) in rows.iter().enumerate() {
        if !ordered_sets(row.sets) {
            invalid = Some((index, RefusedChange::SetOrder));
            break;
        }
        positions.push((row.asset, index));
        if previous.is_some_and(|p| !display_less(&p, &row.asset)) {
            invalid = Some((index, RefusedChange::Order));
            break;
        }
        previous = Some(row.asset);
    }
    let duplicate = first_repeat(&mut positions);
    match (duplicate, invalid) {
        (Some(repeat), Some((failed, _))) if repeat <= failed => {
            Err(refused(RefusedChange::DuplicateChange))
        }
        (_, Some((_, reason))) => Err(refused(reason)),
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
        if origin.tokens.is_empty() {
            return Err(refused(RefusedChange::EmptyOrigin));
        }
        scan_targets(origin.totals.iter().map(|row| (row.target, row.amount)))?;
        scan_rows(origin.tokens)?;
        let mut totals = Vec::new();
        reserve_exact(&mut totals, origin.totals.len());
        for row in origin.totals {
            totals.push((row.target, AmountOwned::from_ref(row.amount.amount())));
        }
        let mut included_totals = Vec::new();
        reserve_exact(&mut included_totals, origin.totals.len());
        for row in origin.totals {
            included_totals.push((row.target, AmountOwned::from_ref(row.amount.amount())));
        }
        let mut rows = Vec::new();
        reserve_exact(&mut rows, origin.tokens.len());
        for row in origin.tokens {
            rows.push((
                row.asset,
                FoldRow {
                    sets: copy_slice(row.sets),
                },
            ));
        }
        // (´def:rvalues:fold-state´) Display order was checked before raw-order normalization.
        rows.sort_unstable_by_key(|row| row.0);
        Ok(Self {
            totals,
            included_totals,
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

    pub fn total(&self, target: OpaqueTarget) -> TotalView<'_> {
        self.totals
            .binary_search_by_key(&target, |(key, _)| *key)
            .map(|index| {
                TotalView::Present(GrossAmount::from_magnitude(
                    self.totals[index].1.as_ref().magnitude(),
                ))
            })
            .unwrap_or(TotalView::Absent(target))
    }

    pub fn totals(&self) -> impl Iterator<Item = (OpaqueTarget, GrossAmount<'_>)> {
        self.totals.iter().map(|(target, amount)| {
            (
                *target,
                GrossAmount::from_magnitude(amount.as_ref().magnitude()),
            )
        })
    }

    pub fn included_total(&self, target: OpaqueTarget) -> TotalView<'_> {
        self.included_totals
            .binary_search_by_key(&target, |(key, _)| *key)
            .map(|index| {
                TotalView::Present(GrossAmount::from_magnitude(
                    self.included_totals[index].1.as_ref().magnitude(),
                ))
            })
            .unwrap_or(TotalView::Absent(target))
    }

    pub fn included_totals(&self) -> impl Iterator<Item = (OpaqueTarget, GrossAmount<'_>)> {
        self.included_totals.iter().map(|(target, amount)| {
            (
                *target,
                GrossAmount::from_magnitude(amount.as_ref().magnitude()),
            )
        })
    }

    fn row_index(&self, asset: TokenAsset) -> Option<usize> {
        self.rows.binary_search_by(|(key, _)| key.cmp(&asset)).ok()
    }

    pub fn apply_entry(&mut self, entry: &EntryValues<'_>) -> Result<Applied, FoldFault> {
        // (´sig:rvalues:fold´) (´alg:rvalues:fold´)
        if is_zero_word(entry.word) {
            return Err(refused(RefusedChange::Word));
        }
        scan_targets(
            entry
                .contributions
                .iter()
                .map(|row| (row.target, row.amount)),
        )?;
        scan_rows(entry.new_tokens)?;
        scan_replacements(entry.replacements)?;
        let mut changed_assets = Vec::new();
        reserve_exact(&mut changed_assets, entry.replacements.len());
        for row in entry.replacements {
            changed_assets.push(row.asset);
        }
        changed_assets.sort_unstable();
        for row in entry.new_tokens {
            if self.row_index(row.asset).is_some() {
                return Err(refused(RefusedChange::NewAlreadyPresent));
            }
            if changed_assets.binary_search(&row.asset).is_ok() {
                return Err(refused(RefusedChange::NewOverlapsOldChange));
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
        reserve_exact(&mut new_rows, entry.new_tokens.len());
        for row in entry.new_tokens {
            new_rows.push(NewPatch {
                asset: row.asset,
                row: FoldRow {
                    sets: copy_slice(row.sets),
                },
            });
        }
        new_rows.sort_unstable_by_key(|row| row.asset);
        let mut contributions = Vec::new();
        reserve_exact(&mut contributions, entry.contributions.len());
        let mut included_totals = Vec::new();
        reserve_exact(&mut included_totals, entry.contributions.len());
        for row in entry.contributions {
            included_totals.push((row.target, AmountOwned::from_ref(row.amount.amount())));
            let old = match self.total(row.target) {
                TotalView::Present(value) => value.amount(),
                TotalView::Absent(_) => GrossAmount::from_magnitude(&[]).amount(),
            };
            contributions.push(TargetPatch {
                target: row.target,
                amount: amount::add(old, row.amount.amount()),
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
        replacements.sort_unstable_by_key(|row| row.asset);

        // (´alg:rvalues:fold´) The complete destination and every nested copy precede installation.
        let total_len = self
            .totals
            .len()
            .checked_add(contributions.len())
            .unwrap_or_else(|| panic!("unable to allocate more memory"));
        let mut merged_totals = Vec::new();
        reserve_exact(&mut merged_totals, total_len);
        let mut contributions = contributions.into_iter().peekable();
        for (target, old) in &self.totals {
            while contributions
                .peek()
                .is_some_and(|patch| patch.target < *target)
            {
                let patch = contributions.next().expect("peeked target");
                merged_totals.push((patch.target, patch.amount));
            }
            if contributions
                .peek()
                .is_some_and(|patch| patch.target == *target)
            {
                let patch = contributions.next().expect("peeked target");
                merged_totals.push((*target, patch.amount));
            } else {
                merged_totals.push((*target, old.clone()));
            }
        }
        for patch in contributions {
            merged_totals.push((patch.target, patch.amount));
        }
        let merged_len = self
            .rows
            .len()
            .checked_add(new_rows.len())
            .unwrap_or_else(|| panic!("unable to allocate more memory"));
        let mut merged = Vec::new();
        reserve_exact(&mut merged, merged_len);
        let mut new_rows = new_rows.into_iter().peekable();
        let mut changed = replacements.into_iter().peekable();
        for (asset, old) in &self.rows {
            while new_rows.peek().is_some_and(|patch| patch.asset < *asset) {
                let patch = new_rows.next().expect("peeked new row");
                merged.push((patch.asset, patch.row));
            }
            let mut row = old.clone();
            if changed.peek().is_some_and(|patch| patch.asset == *asset) {
                let patch = changed.next().expect("peeked old change");
                row.sets = patch.sets;
            }
            merged.push((*asset, row));
        }
        for patch in new_rows {
            merged.push((patch.asset, patch.row));
        }
        // (´req:oracleanswers:atomic-fold´) Installing the cumulative, included and token domains with the word allocates nothing.
        self.totals = merged_totals;
        self.included_totals = included_totals;
        self.rows = merged;
        self.word = entry.word;
        Ok(Applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oracle_reading_types::{TargetContribution, TargetTotal};

    fn asset(last: u8) -> TokenAsset {
        let mut bytes = [0; 32];
        bytes[31] = last;
        TokenAsset::from_bytes(bytes)
    }
    fn target(first: u8) -> OpaqueTarget {
        let mut bytes = [0; 32];
        bytes[0] = first;
        bytes[31] = first.wrapping_add(1);
        OpaqueTarget::from_bytes(bytes)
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

    /// ´test:unit:fold-orders-are-domain-specific´
    #[test]
    fn fold_orders_are_domain_specific() {
        // (´verif:rvalues:fold´) Literal target order and token display order
        // disagree with reversal and with each other for these two byte pairs.
        let mut target_low_bytes = [0; 32];
        target_low_bytes[0] = 1;
        target_low_bytes[31] = 200;
        let mut target_high_bytes = [0; 32];
        target_high_bytes[0] = 2;
        target_high_bytes[31] = 10;
        let target_low = OpaqueTarget::from_bytes(target_low_bytes);
        let target_high = OpaqueTarget::from_bytes(target_high_bytes);
        let token_display_low = TokenAsset::from_bytes(target_high_bytes);
        let token_display_high = TokenAsset::from_bytes(target_low_bytes);
        let ordered_totals = [
            TargetTotal {
                target: target_low,
                amount: GrossAmount::from_magnitude(&[1]),
            },
            TargetTotal {
                target: target_high,
                amount: GrossAmount::from_magnitude(&[1]),
            },
        ];
        let ordered_tokens = [
            TokenRow {
                asset: token_display_low,
                sets: &[set(1)],
            },
            TokenRow {
                asset: token_display_high,
                sets: &[set(2)],
            },
        ];
        let mut ordered_fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            totals: &ordered_totals,
            tokens: &ordered_tokens,
        })
        .unwrap();
        {
            let mut totals_view = ordered_fold.totals();
            assert_eq!(totals_view.next().map(|(key, _)| key), Some(target_low));
            assert_eq!(totals_view.next().map(|(key, _)| key), Some(target_high));
            assert!(totals_view.next().is_none());
            let mut rows_view = ordered_fold.rows();
            assert_eq!(
                rows_view.next().map(|(key, _)| key),
                Some(token_display_high)
            );
            assert_eq!(
                rows_view.next().map(|(key, _)| key),
                Some(token_display_low)
            );
            assert!(rows_view.next().is_none());
        }
        assert!(matches!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &[ordered_totals[1], ordered_totals[0]],
                tokens: &ordered_tokens,
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert!(matches!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &ordered_totals,
                tokens: &[ordered_tokens[1], ordered_tokens[0]],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        let ordered_contributions = [
            TargetContribution {
                target: target_low,
                amount: GrossAmount::from_magnitude(&[2]),
            },
            TargetContribution {
                target: target_high,
                amount: GrossAmount::from_magnitude(&[2]),
            },
        ];
        let ordered_replacements = [
            Replacement {
                asset: token_display_low,
                sets: &[set(3)],
            },
            Replacement {
                asset: token_display_high,
                sets: &[set(4)],
            },
        ];
        assert!(matches!(
            ordered_fold.apply_entry(&EntryValues {
                word: word(1),
                contributions: &[ordered_contributions[1], ordered_contributions[0]],
                new_tokens: &[],
                replacements: &ordered_replacements,
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert!(matches!(
            ordered_fold.apply_entry(&EntryValues {
                word: word(1),
                contributions: &ordered_contributions,
                new_tokens: &[],
                replacements: &[ordered_replacements[1], ordered_replacements[0]],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert_eq!(ordered_fold.word(), word(0));
        ordered_fold
            .apply_entry(&EntryValues {
                word: word(1),
                contributions: &ordered_contributions,
                new_tokens: &[],
                replacements: &ordered_replacements,
            })
            .unwrap();
        assert!(
            matches!(ordered_fold.total(target_low), TotalView::Present(value) if value.amount().magnitude() == [3])
        );
        assert!(
            matches!(ordered_fold.total(target_high), TotalView::Present(value) if value.amount().magnitude() == [3])
        );
        assert!(
            matches!(ordered_fold.row(token_display_low), FoldView::Present(row) if row.sets() == [set(3)])
        );
        assert!(
            matches!(ordered_fold.row(token_display_high), FoldView::Present(row) if row.sets() == [set(4)])
        );

        // A token-only Entry advances the word while both target totals stay put.
        let recognized_token = asset(9);
        ordered_fold
            .apply_entry(&EntryValues {
                word: word(2),
                contributions: &[],
                new_tokens: &[TokenRow {
                    asset: recognized_token,
                    sets: &[],
                }],
                replacements: &[Replacement {
                    asset: token_display_low,
                    sets: &[set(5)],
                }],
            })
            .unwrap();
        assert_eq!(ordered_fold.word(), word(2));
        assert_eq!(ordered_fold.included_totals().count(), 0);
        assert!(
            matches!(ordered_fold.total(target_low), TotalView::Present(value) if value.amount().magnitude() == [3])
        );
        assert!(
            matches!(ordered_fold.total(target_high), TotalView::Present(value) if value.amount().magnitude() == [3])
        );
        assert_eq!(ordered_fold.totals().count(), 2);
        assert!(
            matches!(ordered_fold.row(token_display_low), FoldView::Present(row) if row.sets() == [set(5)])
        );
        assert!(matches!(
            ordered_fold.row(recognized_token),
            FoldView::Present(row) if row.sets().is_empty()
        ));
        assert!(matches!(
            ordered_fold.total(OpaqueTarget::from_bytes(*recognized_token.as_bytes())),
            TotalView::Absent(_)
        ));
    }

    /// ´test:unit:fold-is-atomic-and-empty-change-advances-word´
    #[test]
    fn fold_is_atomic_and_empty_change_advances_word() {
        // (´verif:rvalues:fold´) (´ex:rvalues:fold´)
        let x = target(1);
        let y = target(2);
        let a = asset(1);
        let b = TokenAsset::from_bytes(*x.as_bytes());
        let totals = [TargetTotal {
            target: x,
            amount: GrossAmount::from_magnitude(&[255; 8]),
        }];
        let tokens = [TokenRow {
            asset: a,
            sets: &[set(1), set(2)],
        }];
        let mut fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            totals: &totals,
            tokens: &tokens,
        })
        .unwrap();
        assert!(matches!(fold.total(y), TotalView::Absent(t) if t == y));
        assert!(matches!(fold.row(b), FoldView::Absent(key) if key == b));
        let new_tokens = [TokenRow {
            asset: b,
            sets: &[],
        }];
        let contributions = [
            TargetContribution {
                target: x,
                amount: GrossAmount::from_magnitude(&[1]),
            },
            TargetContribution {
                target: y,
                amount: GrossAmount::from_magnitude(&[9]),
            },
        ];
        fold.apply_entry(&EntryValues {
            word: word(1),
            contributions: &contributions,
            new_tokens: &new_tokens,
            replacements: &[Replacement {
                asset: a,
                sets: &[set(3)],
            }],
        })
        .unwrap();
        let TotalView::Present(total) = fold.total(x) else {
            panic!("total");
        };
        assert_eq!(total.amount().magnitude(), &[1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let TotalView::Present(total) = fold.total(y) else {
            panic!("new total");
        };
        assert_eq!(total.amount().magnitude(), &[9]);
        assert!(
            matches!(fold.included_total(x), TotalView::Present(value) if value.amount().magnitude() == [1])
        );
        assert!(
            matches!(fold.included_total(y), TotalView::Present(value) if value.amount().magnitude() == [9])
        );
        let FoldView::Present(row) = fold.row(a) else {
            panic!("old token");
        };
        assert_eq!(row.sets(), &[set(3)]);
        assert!(matches!(fold.row(b), FoldView::Present(row) if row.sets().is_empty()));
        assert_eq!(fold.word(), word(1));
        fold.apply_entry(&EntryValues {
            word: word(2),
            contributions: &[],
            new_tokens: &[],
            replacements: &[],
        })
        .unwrap();
        assert_eq!(fold.word(), word(2));
        assert!(matches!(fold.included_total(x), TotalView::Absent(_)));
        // (´verif:rvalues:fold´) Zero inclusion is present without changing cumulative x.
        fold.apply_entry(&EntryValues {
            word: word(3),
            contributions: &[TargetContribution {
                target: x,
                amount: GrossAmount::from_magnitude(&[0]),
            }],
            new_tokens: &[],
            replacements: &[],
        })
        .unwrap();
        assert!(
            matches!(fold.included_total(x), TotalView::Present(value) if amount::is_zero(value.amount()))
        );
        assert!(
            matches!(fold.total(x), TotalView::Present(value) if value.amount().magnitude() == [1, 0, 0, 0, 0, 0, 0, 0, 0])
        );
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(4),
                contributions: &[
                    TargetContribution {
                        target: x,
                        amount: GrossAmount::from_magnitude(&[1])
                    },
                    TargetContribution {
                        target: x,
                        amount: GrossAmount::from_magnitude(&[0])
                    },
                ],
                new_tokens: &[],
                replacements: &[],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::DuplicateChange)
            })
        ));
        assert_eq!(fold.word(), word(3));
        let mut zero_origin = FoldState::from_origin(&OriginValues {
            word: word(0),
            totals: &[TargetTotal {
                target: x,
                amount: GrossAmount::from_magnitude(&[]),
            }],
            tokens: &tokens,
        })
        .unwrap();
        assert!(
            matches!(zero_origin.total(x), TotalView::Present(value) if value.amount().magnitude().is_empty())
        );
        assert!(
            matches!(zero_origin.included_total(x), TotalView::Present(value) if value.amount().magnitude().is_empty())
        );
        // (´verif:rvalues:fold´) Absent-to-present zero and no inclusion have different views.
        zero_origin
            .apply_entry(&EntryValues {
                word: word(1),
                contributions: &[TargetContribution {
                    target: y,
                    amount: GrossAmount::from_magnitude(&[0, 0]),
                }],
                new_tokens: &[],
                replacements: &[],
            })
            .unwrap();
        assert!(
            matches!(zero_origin.total(y), TotalView::Present(value) if amount::is_zero(value.amount()))
        );
        assert!(
            matches!(zero_origin.included_total(y), TotalView::Present(value) if amount::is_zero(value.amount()))
        );
        zero_origin
            .apply_entry(&EntryValues {
                word: word(2),
                contributions: &[],
                new_tokens: &[],
                replacements: &[],
            })
            .unwrap();
        assert!(
            matches!(zero_origin.total(y), TotalView::Present(value) if amount::is_zero(value.amount()))
        );
        assert!(matches!(zero_origin.included_total(y), TotalView::Absent(key) if key == y));
        let marker = FoldState::from_origin(&OriginValues {
            word: word(0),
            totals: &[],
            tokens: &[TokenRow {
                asset: a,
                sets: &[],
            }],
        })
        .unwrap();
        assert!(matches!(marker.total(x), TotalView::Absent(key) if key == x));
        assert!(matches!(marker.row(a), FoldView::Present(row) if row.sets().is_empty()));

        assert!(matches!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &[
                    TargetTotal {
                        target: y,
                        amount: GrossAmount::from_magnitude(&[1])
                    },
                    TargetTotal {
                        target: x,
                        amount: GrossAmount::from_magnitude(&[1])
                    },
                ],
                tokens: &tokens,
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert!(matches!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &[
                    TargetTotal {
                        target: x,
                        amount: GrossAmount::from_magnitude(&[1])
                    },
                    TargetTotal {
                        target: x,
                        amount: GrossAmount::from_magnitude(&[1])
                    },
                ],
                tokens: &tokens,
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::DuplicateChange)
            })
        ));
        assert!(matches!(
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &[],
                tokens: &[tokens[0], tokens[0]],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(3),
                contributions: &[],
                new_tokens: &[TokenRow {
                    asset: a,
                    sets: &[]
                }],
                replacements: &[],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::NewAlreadyPresent)
            })
        ));
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(3),
                contributions: &[],
                new_tokens: &[],
                replacements: &[Replacement {
                    asset: asset(9),
                    sets: &[]
                }],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::MissingOldAsset)
            })
        ));
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(3),
                contributions: &[],
                new_tokens: &[],
                replacements: &[Replacement {
                    asset: a,
                    sets: &[set(3)]
                }],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::UnchangedReplacement)
            })
        ));
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(3),
                contributions: &[],
                new_tokens: &[],
                replacements: &[
                    Replacement {
                        asset: b,
                        sets: &[set(4)]
                    },
                    Replacement {
                        asset: a,
                        sets: &[set(4)]
                    },
                ],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::Order)
            })
        ));
        assert!(matches!(
            fold.apply_entry(&EntryValues {
                word: word(3),
                contributions: &[],
                new_tokens: &[],
                replacements: &[
                    Replacement {
                        asset: a,
                        sets: &[set(4)]
                    },
                    Replacement {
                        asset: a,
                        sets: &[set(4)]
                    },
                ],
            }),
            Err(FoldFault {
                kind: FoldFaultKind::Refused(RefusedChange::DuplicateChange)
            })
        ));
        assert_eq!(fold.word(), word(3));
    }

    /// ´test:unit:fold-reservation-panic-keeps-state´
    #[test]
    fn fold_reservation_panic_keeps_state() {
        // (´verif:rvalues:resources´)
        let x = target(1);
        let a = asset(1);
        let totals = [TargetTotal {
            target: x,
            amount: GrossAmount::from_magnitude(&[1]),
        }];
        let tokens = [TokenRow {
            asset: a,
            sets: &[set(1)],
        }];
        let mut fold = FoldState::from_origin(&OriginValues {
            word: word(0),
            totals: &totals,
            tokens: &tokens,
        })
        .unwrap();
        // (´verif:rvalues:resources´) The included destination follows prior private copies.
        crate::storage::fail_after(Some(3));
        let failed = std::panic::catch_unwind(|| {
            FoldState::from_origin(&OriginValues {
                word: word(0),
                totals: &totals,
                tokens: &tokens,
            })
        });
        crate::storage::fail_after(None);
        assert_eq!(
            failed.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        let entry = EntryValues {
            word: word(1),
            contributions: &[TargetContribution {
                target: x,
                amount: GrossAmount::from_magnitude(&[2]),
            }],
            new_tokens: &[],
            replacements: &[Replacement {
                asset: a,
                sets: &[set(2)],
            }],
        };
        crate::storage::fail_after(Some(11));
        let failed =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fold.apply_entry(&entry)));
        crate::storage::fail_after(None);
        assert_eq!(
            failed.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(fold.word(), word(0));
        assert!(
            matches!(fold.total(x), TotalView::Present(total) if total.amount().magnitude() == [1])
        );
        assert!(
            matches!(fold.included_total(x), TotalView::Present(total) if total.amount().magnitude() == [1])
        );
        assert!(matches!(fold.row(a), FoldView::Present(row) if row.sets() == [set(1)]));
    }
}
