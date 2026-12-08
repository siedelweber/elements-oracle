//! Shared exact magnitude and per-asset arithmetic (´constr:lccharge:shared´).

use core::cmp::Ordering;
use elements_witness_types::NativeAsset;

// Three borrowed report slices contain fewer than 2^66 rows on this target;
// a column sum, including carry, fits in u128 (´alg:bcheck:balance´).
const _: () = assert!(usize::BITS <= 64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsignedMagnitude<'a>(&'a [u8]);
impl<'a> UnsignedMagnitude<'a> {
    pub const fn from_bytes(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }
    pub const fn as_bytes(self) -> &'a [u8] {
        self.0
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AmountRow<'a> {
    pub asset: NativeAsset,
    pub amount: UnsignedMagnitude<'a>,
    pub credit: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct FeeRow<'a> {
    pub amount: UnsignedMagnitude<'a>,
    pub fee: bool,
}

pub(crate) trait AmountRows<'a> {
    fn row_count(&self) -> u128;
    fn row_at(&self, index: u128) -> AmountRow<'a>;
}
pub(crate) trait FeeRows<'a> {
    fn fee_count(&self) -> usize;
    fn fee_at(&self, index: usize) -> FeeRow<'a>;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AmountFault {
    InsufficientFunds(NativeAsset),
    Surplus(NativeAsset),
}

pub(crate) fn same_asset(left: NativeAsset, right: NativeAsset) -> bool {
    left.as_bytes() == right.as_bytes()
}
pub(crate) fn asset_eq(left: NativeAsset, right: NativeAsset) -> bool {
    same_asset(left, right)
}
fn significant(amount: UnsignedMagnitude<'_>) -> &[u8] {
    let bytes = amount.as_bytes();
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    &bytes[first..]
}
pub(crate) fn amount_eq(left: UnsignedMagnitude<'_>, right: UnsignedMagnitude<'_>) -> bool {
    significant(left) == significant(right)
}
pub(crate) fn is_positive(value: UnsignedMagnitude<'_>) -> bool {
    !significant(value).is_empty()
}
pub(crate) fn amount_belongs_to(row: AmountRow<'_>, asset: NativeAsset) -> bool {
    same_asset(row.asset, asset)
}
pub(crate) fn assert_amount_belongs_to(row: AmountRow<'_>, asset: NativeAsset) {
    // (´inv:composition:exact-amounts´)
    debug_assert!(amount_belongs_to(row, asset));
}
fn amount_byte(amount: UnsignedMagnitude<'_>, column: usize) -> u8 {
    let bytes = amount.as_bytes();
    if column >= bytes.len() {
        0
    } else {
        bytes[bytes.len() - 1 - column]
    }
}
fn sum_column<'a, R: AmountRows<'a>>(
    rows: &R,
    asset: NativeAsset,
    credit: bool,
    column: usize,
) -> u128 {
    let mut sum = 0u128;
    for index in 0..rows.row_count() {
        let row = rows.row_at(index);
        if same_asset(row.asset, asset) && row.credit == credit {
            assert_amount_belongs_to(row, asset);
            sum += u128::from(amount_byte(row.amount, column));
        }
    }
    sum
}
fn balance_ordering<'a, R: AmountRows<'a>>(rows: &R, asset: NativeAsset) -> Ordering {
    let mut longest = 0usize;
    for index in 0..rows.row_count() {
        let row = rows.row_at(index);
        if same_asset(row.asset, asset) {
            longest = longest.max(row.amount.as_bytes().len());
        }
    }
    let mut credit_carry = 0u128;
    let mut debit_carry = 0u128;
    let mut ordering = Ordering::Equal;
    // Do not form longest + carry space in usize (´alg:bcheck:balance´).
    for column in 0..longest {
        let credit = sum_column(rows, asset, true, column) + credit_carry;
        let debit = sum_column(rows, asset, false, column) + debit_carry;
        let credit_byte = (credit & 255) as u8;
        let debit_byte = (debit & 255) as u8;
        credit_carry = credit >> 8;
        debit_carry = debit >> 8;
        if credit_byte != debit_byte {
            ordering = credit_byte.cmp(&debit_byte);
        }
    }
    while credit_carry != 0 || debit_carry != 0 {
        let credit_byte = (credit_carry & 255) as u8;
        let debit_byte = (debit_carry & 255) as u8;
        credit_carry >>= 8;
        debit_carry >>= 8;
        if credit_byte != debit_byte {
            ordering = credit_byte.cmp(&debit_byte);
        }
    }
    ordering
}
pub(crate) fn fee_ordering<'a, R: FeeRows<'a>>(
    rows: &R,
    maximum: UnsignedMagnitude<'_>,
) -> Ordering {
    let mut longest = maximum.as_bytes().len();
    for index in 0..rows.fee_count() {
        let row = rows.fee_at(index);
        if row.fee {
            longest = longest.max(row.amount.as_bytes().len());
        }
    }
    let mut carry = 0u128;
    let mut ordering = Ordering::Equal;
    for column in 0..longest {
        let mut sum = 0u128;
        for index in 0..rows.fee_count() {
            let row = rows.fee_at(index);
            if row.fee {
                sum += u128::from(amount_byte(row.amount, column));
            }
        }
        let total = sum + carry;
        let fee_byte = (total & 255) as u8;
        carry = total >> 8;
        let ceiling_byte = amount_byte(maximum, column);
        if fee_byte != ceiling_byte {
            ordering = fee_byte.cmp(&ceiling_byte);
        }
    }
    while carry != 0 {
        let fee_byte = (carry & 255) as u8;
        carry >>= 8;
        if fee_byte != 0 {
            ordering = Ordering::Greater;
        }
    }
    ordering
}
pub(crate) fn check_balance<'a, R: AmountRows<'a>>(rows: &R) -> Result<(), AmountFault> {
    for index in 0..rows.row_count() {
        let asset = rows.row_at(index).asset;
        let mut earlier = false;
        for prior in 0..index {
            if same_asset(asset, rows.row_at(prior).asset) {
                earlier = true;
                break;
            }
        }
        if earlier {
            continue;
        }
        match balance_ordering(rows, asset) {
            Ordering::Less => return Err(AmountFault::InsufficientFunds(asset)),
            Ordering::Greater => return Err(AmountFault::Surplus(asset)),
            Ordering::Equal => {}
        }
    }
    Ok(())
}
