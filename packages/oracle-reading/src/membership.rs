//! Indexed request-local word membership (´alg:rcompare:membership´).

use oracle_reading_types::{DeclaredWord, TokenAsset};

use crate::preparation::Prepared;

pub(crate) fn contains<B>(
    asset: TokenAsset,
    word: DeclaredWord,
    prepared: &mut Prepared<'_, '_, B>,
) -> bool {
    if let Some(value) = prepared.memo.get(&(asset, word)) {
        return *value;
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
    // (´alg:rcompare:membership´) Memo insertion has the map prerequisite in (´cav:rvalues:allocation´).
    prepared.memo.insert((asset, word), value);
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
    }
}
