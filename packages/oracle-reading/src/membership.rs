//! Indexed request-local word membership (´alg:rcompare:membership´).

use oracle_reading_types::{DeclaredWord, TokenAsset};

use crate::budget::{Exhausted, MembershipBudget};
use crate::preparation::Prepared;

pub(crate) fn contains<B>(
    asset: TokenAsset,
    word: DeclaredWord,
    prepared: &mut Prepared<'_, '_, B>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    budget.ordered(prepared.memo.len(), 64, 0)?;
    if let Some(value) = prepared.memo.get(&(asset, word)) {
        return Ok(*value);
    }
    budget.ordered(prepared.rows.len(), 32, 0)?;
    let row_names = prepared
        .rows
        .get(&asset)
        .copied()
        .flatten()
        .map_or(&[][..], |row| row.sets);
    budget.ordered(prepared.incidence.len(), 32, 0)?;
    let word_names = prepared.incidence.get(&word).map_or(&[][..], Vec::as_slice);
    let (shorter, longer) = if row_names.len() <= word_names.len() {
        (row_names, word_names)
    } else {
        (word_names, row_names)
    };
    let mut value = false;
    for name in shorter {
        budget.work(1)?;
        budget.ordered(longer.len(), 32, 0)?;
        if longer.binary_search(name).is_ok() {
            value = true;
            break;
        }
    }
    budget.ordered(
        prepared.memo.len(),
        64,
        core::mem::size_of::<((TokenAsset, DeclaredWord), bool)>(),
    )?;
    let reservation = prepared.reservation.checked_add(256).ok_or(Exhausted)?;
    budget.reserve_temp(256)?;
    prepared.memo.insert((asset, word), value);
    prepared.reservation = reservation;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preparation::prepare;
    use crate::{MembershipCeilings, MembershipUsage};
    use oracle_reading_types::{
        Act, ActId, ActorName, CommitmentWord, Coordinate, GrossAmount, KeySetName, NamedWords,
        NewRow, Opening, Operands, PositionInput, RootName,
    };

    fn role(last: u8) -> [u8; 32] {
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
        let mut budget = MembershipBudget::new(limits());
        let mut prepared = prepare(&operands, &position, &(), &mut budget).unwrap();
        assert_eq!(contains(a, d, &mut prepared, &mut budget), Ok(true));
        let before: MembershipUsage = budget.usage();
        assert_eq!(contains(a, d, &mut prepared, &mut budget), Ok(true));
        assert_eq!(budget.usage().temporary_bytes, before.temporary_bytes);
        assert_eq!(budget.usage().work_units - before.work_units, 1_560);
        assert_eq!(contains(b, d, &mut prepared, &mut budget), Ok(false));
        assert_eq!(contains(b, e, &mut prepared, &mut budget), Ok(true));
    }
}
