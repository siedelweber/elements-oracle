//! Exact arbitrary-length magnitudes (´alg:rvalues:amount´) (´alg:rvalues:add´).

use core::cmp::Ordering;
use oracle_reading_types::AmountRef;

use crate::storage::{copy_slice, reserve_exact};

#[derive(Debug, Eq, PartialEq)]
pub struct AmountOwned {
    bytes: Vec<u8>,
}

impl Clone for AmountOwned {
    fn clone(&self) -> Self {
        // (´alg:rvalues:fold´) Nested owned bytes are reserved through the storage helper.
        Self {
            bytes: copy_slice(&self.bytes),
        }
    }
}

impl AmountOwned {
    pub fn as_ref(&self) -> AmountRef<'_> {
        AmountRef::from_magnitude(&self.bytes)
    }

    pub(crate) fn from_ref(value: AmountRef<'_>) -> Self {
        Self {
            bytes: copy_slice(significant(value)),
        }
    }
}

fn significant(amount: AmountRef<'_>) -> &[u8] {
    let bytes = amount.magnitude();
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    &bytes[first..]
}

pub(crate) fn compare(a: AmountRef<'_>, b: AmountRef<'_>) -> Ordering {
    let a = significant(a);
    let b = significant(b);
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

pub(crate) fn is_zero(value: AmountRef<'_>) -> bool {
    significant(value).is_empty()
}

pub(crate) fn add(a: AmountRef<'_>, b: AmountRef<'_>) -> AmountOwned {
    // (´alg:rvalues:add´) Required storage is established before writing any digit.
    let a = significant(a);
    let b = significant(b);
    let length = a
        .len()
        .max(b.len())
        .checked_add(1)
        .unwrap_or_else(|| panic!("unable to allocate more memory"));
    let mut bytes = Vec::new();
    reserve_exact(&mut bytes, length);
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
        bytes.push(sum as u8);
        carry = sum >> 8;
    }
    if carry != 0 {
        bytes.push(carry as u8);
    }
    bytes.reverse();
    AmountOwned { bytes }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ´test:unit:exact-comparison-and-carry´
    #[test]
    fn exact_comparison_and_carry() {
        // (´verif:rvalues:roles´)
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&[]),
                AmountRef::from_magnitude(&[0, 0])
            ),
            Ordering::Equal
        );
        let large = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&large),
                AmountRef::from_magnitude(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 0])
            ),
            Ordering::Equal
        );
        assert_eq!(
            compare(
                AmountRef::from_magnitude(&large),
                AmountRef::from_magnitude(&[255; 8])
            ),
            Ordering::Greater
        );
        assert_eq!(
            add(
                AmountRef::from_magnitude(&[255; 8]),
                AmountRef::from_magnitude(&[1])
            )
            .as_ref()
            .magnitude(),
            &large
        );
    }
}
