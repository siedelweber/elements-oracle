//! Indexed request-local word membership (´alg:rcompare:membership´).

use oracle_reading_types::{DeclaredWord, TokenAsset};

use crate::preparation::Prepared;
use crate::storage::{reserve, reserve_exact};

type MemoEntry = ((TokenAsset, DeclaredWord), bool);

fn memo_lookup(runs: &[Vec<MemoEntry>], key: (TokenAsset, DeclaredWord)) -> Option<bool> {
    for run in runs {
        if let Ok(index) = run.binary_search_by(|(candidate, _)| candidate.cmp(&key)) {
            return Some(run[index].1);
        }
    }
    None
}

fn merged(left: &[MemoEntry], right: &[MemoEntry]) -> Vec<MemoEntry> {
    let length = left
        .len()
        .checked_add(right.len())
        .unwrap_or_else(|| panic!("unable to allocate more memory"));
    let mut result = Vec::new();
    reserve_exact(&mut result, length);
    let mut a = 0;
    let mut b = 0;
    while a < left.len() && b < right.len() {
        if left[a].0 < right[b].0 {
            result.push(left[a]);
            a += 1;
        } else {
            result.push(right[b]);
            b += 1;
        }
    }
    for entry in &left[a..] {
        result.push(*entry);
    }
    for entry in &right[b..] {
        result.push(*entry);
    }
    result
}

fn memo_insert(runs: &mut Vec<Vec<MemoEntry>>, entry: MemoEntry) {
    // (´alg:rcompare:membership´) Complete each run merge before installing a new level.
    let mut carry = Vec::new();
    reserve_exact(&mut carry, 1);
    carry.push(entry);
    let mut level = 0;
    while level < runs.len() && !runs[level].is_empty() {
        carry = merged(&runs[level], &carry);
        level += 1;
    }
    if level == runs.len() {
        reserve(runs, 1);
        runs.push(Vec::new());
    }
    for run in &mut runs[..level] {
        drop(core::mem::take(run));
    }
    runs[level] = carry;
}

pub(crate) fn contains<B>(
    asset: TokenAsset,
    word: DeclaredWord,
    prepared: &mut Prepared<'_, '_, B>,
) -> bool {
    if let Some(value) = memo_lookup(&prepared.memo, (asset, word)) {
        return value;
    }
    let row_names = prepared
        .rows
        .get(&asset)
        .copied()
        .flatten()
        .map_or(&[][..], |row| row.sets);
    let word_names = prepared.incidence.get(&word).map_or(&[][..], Vec::as_slice);
    let (shorter, longer) = if row_names.len() <= word_names.len() {
        (row_names, word_names)
    } else {
        (word_names, row_names)
    };
    let value = shorter
        .iter()
        .any(|name| longer.binary_search(name).is_ok());
    memo_insert(&mut prepared.memo, ((asset, word), value));
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preparation::prepare;
    use oracle_reading_types::{
        Act, ActId, ActorName, CommitmentWord, Coordinate, GrossAmount, KeySetName, NamedWords,
        NewRow, Opening, Operands, PositionInput, RootName,
    };

    fn role(last: u8) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[31] = last;
        bytes
    }
    /// ´test:unit:indexed-membership-and-memo´
    #[test]
    fn indexed_membership_and_memo() {
        // (´verif:rcompare:membership´)
        let a = TokenAsset::from_bytes(role(1));
        let b = TokenAsset::from_bytes(role(2));
        let s1 = KeySetName::from_bytes(role(1));
        let s2 = KeySetName::from_bytes(role(2));
        let d = DeclaredWord::from_bytes(role(1));
        let e = DeclaredWord::from_bytes(role(2));
        let x = ActorName::from_bytes(role(1));
        let acts = [Act {
            id: ActId::from_bytes(role(1)),
            author: x,
        }];
        let openings = [Opening {
            author: x,
            asset: a,
        }];
        let operands = Operands {
            root: RootName::from_bytes(role(1)),
            frame: &[],
            q: &acts,
            a: &[],
            openings: &openings,
            words: &[oracle_reading_types::ActWords {
                act: acts[0].id,
                words: &[d],
            }],
        };
        let rows = [
            Coordinate::Present(NewRow {
                asset: a,
                gross: GrossAmount::from_magnitude(&[1]),
                sets: &[s1],
            }),
            Coordinate::Present(NewRow {
                asset: b,
                gross: GrossAmount::from_magnitude(&[1]),
                sets: &[s2],
            }),
        ];
        let sets = [
            NamedWords {
                name: s1,
                words: &[d, e],
            },
            NamedWords {
                name: s2,
                words: &[e],
            },
        ];
        let position = PositionInput::Proposed {
            rows: &rows,
            sets: &sets,
            proposed_word: CommitmentWord::from_bytes(role(1)),
        };
        let mut prepared = prepare(&operands, &position, &()).unwrap();
        assert!(contains(a, d, &mut prepared));
        assert!(contains(a, d, &mut prepared));
        assert!(!contains(b, d, &mut prepared));
        assert!(contains(b, e, &mut prepared));
        assert!(contains(a, e, &mut prepared));
        for last in 3..=6 {
            assert!(!contains(
                a,
                DeclaredWord::from_bytes(role(last)),
                &mut prepared
            ));
        }
        // (´verif:rcompare:membership´) Eight distinct questions merge through three levels.
        assert_eq!(prepared.memo.len(), 4);
        assert_eq!(prepared.memo[3].len(), 8);
        assert!(contains(a, d, &mut prepared));
        assert!(!contains(b, d, &mut prepared));
        assert!(!contains(
            a,
            DeclaredWord::from_bytes(role(7)),
            &mut prepared
        ));
        crate::storage::fail_after(Some(1));
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            contains(a, DeclaredWord::from_bytes(role(8)), &mut prepared)
        }));
        crate::storage::fail_after(None);
        assert_eq!(
            failed
                .expect_err("run destination must fail")
                .downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert!(contains(a, d, &mut prepared));
        assert!(!contains(b, d, &mut prepared));
    }
}
