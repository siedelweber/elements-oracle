//! Exact arbitrary-length magnitudes (´alg:rvalues:amount´) (´alg:rvalues:add´).

use core::cmp::Ordering;
use oracle_reading_types::AmountRef;

use crate::budget::{Exhausted, MembershipBudget};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmountOwned {
    bytes: Vec<u8>,
}

impl AmountOwned {
    pub fn as_ref(&self) -> AmountRef<'_> {
        AmountRef::from_magnitude(&self.bytes)
    }

    pub(crate) fn capacity(&self) -> usize {
        self.bytes.capacity()
    }

    pub(crate) fn from_ref(
        value: AmountRef<'_>,
        budget: &mut MembershipBudget,
    ) -> Result<Self, Exhausted> {
        let bytes = significant(value, budget)?;
        budget.work(bytes.len())?;
        if bytes.len() > isize::MAX as usize {
            return Err(Exhausted);
        }
        let mut owned = Vec::with_capacity(bytes.len());
        owned.extend_from_slice(bytes);
        Ok(Self { bytes: owned })
    }
}

fn significant<'a>(
    amount: AmountRef<'a>,
    budget: &mut MembershipBudget,
) -> Result<&'a [u8], Exhausted> {
    let bytes = amount.magnitude();
    budget.work(bytes.len())?;
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    Ok(&bytes[first..])
}

pub(crate) fn compare(
    a: AmountRef<'_>,
    b: AmountRef<'_>,
    budget: &mut MembershipBudget,
) -> Result<Ordering, Exhausted> {
    let a = significant(a, budget)?;
    let b = significant(b, budget)?;
    budget.work(a.len().min(b.len()))?;
    Ok(a.len().cmp(&b.len()).then_with(|| a.cmp(b)))
}

pub(crate) fn is_zero(
    value: AmountRef<'_>,
    budget: &mut MembershipBudget,
) -> Result<bool, Exhausted> {
    Ok(significant(value, budget)?.is_empty())
}

pub(crate) fn add(
    a: AmountRef<'_>,
    b: AmountRef<'_>,
    budget: &mut MembershipBudget,
) -> Result<AmountOwned, Exhausted> {
    let a = significant(a, budget)?;
    let b = significant(b, budget)?;
    let length = a.len().max(b.len()).checked_add(1).ok_or(Exhausted)?;
    if length > isize::MAX as usize {
        return Err(Exhausted);
    }
    let work = length.checked_mul(4).ok_or(Exhausted)?;
    budget.work(work)?;
    budget.reserve_temp(length)?;
    let mut bytes = vec![0; length];
    let mut carry: u16 = 0;
    for offset in 0..length - 1 {
        let left = a
            .get(a.len().wrapping_sub(1 + offset))
            .copied()
            .unwrap_or(0);
        let right = b
            .get(b.len().wrapping_sub(1 + offset))
            .copied()
            .unwrap_or(0);
        let sum = u16::from(left) + u16::from(right) + carry;
        bytes[length - 1 - offset] = sum as u8;
        carry = sum >> 8;
    }
    bytes[0] = carry as u8;
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    if first > 0 {
        bytes.drain(..first);
    }
    budget.release_temp(length);
    Ok(AmountOwned { bytes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MembershipCeilings;

    fn budget() -> MembershipBudget {
        MembershipBudget::new(MembershipCeilings {
            input_bytes: 1000,
            work_units: 1000,
            temporary_bytes: 1000,
            resident_bytes: 1000,
            output_bytes: 0,
        })
    }

    /// ´test:unit:exact-comparison-and-carry´
    #[test]
    fn exact_comparison_and_carry() {
        // (´verif:rvalues:roles´)
        let mut meter = budget();
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&[]),
                AmountRef::from_magnitude(&[0, 0]),
                &mut meter
            ),
            Ok(Ordering::Equal)
        );
        let large = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&large),
                AmountRef::from_magnitude(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 0]),
                &mut meter
            ),
            Ok(Ordering::Equal)
        );
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&large),
                AmountRef::from_magnitude(&[255; 8]),
                &mut meter
            ),
            Ok(Ordering::Greater)
        );
        let added = add(
            AmountRef::from_magnitude(&[255; 8]),
            AmountRef::from_magnitude(&[1]),
            &mut meter,
        )
        .unwrap();
        assert_eq!(added.as_ref().magnitude(), &large);
    }
}
