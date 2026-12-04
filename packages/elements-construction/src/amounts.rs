//! Shared exact magnitude and per-asset arithmetic (´constr:lccharge:shared´).

use core::cmp::Ordering;
use elements_oracle::border::Dimension;
use elements_witness_types::NativeAsset;

use crate::accounting::{ChargeFault, ConstructionCharge};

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
    fn row_count(&self) -> Result<usize, ChargeFault>;
    fn row_at(&self, index: usize) -> AmountRow<'a>;
}

pub(crate) trait FeeRows<'a> {
    fn fee_count(&self) -> usize;
    fn fee_at(&self, index: usize) -> FeeRow<'a>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AmountFault {
    Charge(ChargeFault),
    InsufficientFunds(NativeAsset),
    Surplus(NativeAsset),
}

impl From<ChargeFault> for AmountFault {
    fn from(value: ChargeFault) -> Self {
        Self::Charge(value)
    }
}

pub(crate) fn same_asset(left: NativeAsset, right: NativeAsset) -> bool {
    left.as_bytes() == right.as_bytes()
}

pub(crate) fn asset_eq(
    left: NativeAsset,
    right: NativeAsset,
    charge: &mut ConstructionCharge,
) -> Result<bool, ChargeFault> {
    charge.reserve_work(32)?;
    Ok(same_asset(left, right))
}

fn significant<'a>(
    amount: UnsignedMagnitude<'a>,
    charge: &mut ConstructionCharge,
) -> Result<&'a [u8], ChargeFault> {
    let bytes = amount.as_bytes();
    let mut first = 0;
    for byte in bytes {
        charge.reserve_work(1)?;
        if *byte != 0 {
            break;
        }
        first += 1;
    }
    Ok(&bytes[first..])
}

pub(crate) fn amount_eq(
    left: UnsignedMagnitude<'_>,
    right: UnsignedMagnitude<'_>,
    charge: &mut ConstructionCharge,
) -> Result<bool, ChargeFault> {
    let left = significant(left, charge)?;
    let right = significant(right, charge)?;
    if left.len() != right.len() {
        return Ok(false);
    }
    for (a, b) in left.iter().zip(right) {
        charge.reserve_work(1)?;
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn is_positive(
    value: UnsignedMagnitude<'_>,
    charge: &mut ConstructionCharge,
) -> Result<bool, ChargeFault> {
    Ok(!significant(value, charge)?.is_empty())
}

pub(crate) fn amount_belongs_to(row: AmountRow<'_>, asset: NativeAsset) -> bool {
    same_asset(row.asset, asset)
}

pub(crate) fn assert_amount_belongs_to(row: AmountRow<'_>, asset: NativeAsset) {
    // (´inv:composition:exact-amounts´)
    debug_assert!(amount_belongs_to(row, asset));
}

fn amount_byte(
    amount: UnsignedMagnitude<'_>,
    column: usize,
    charge: &mut ConstructionCharge,
) -> Result<u8, ChargeFault> {
    let bytes = amount.as_bytes();
    if column >= bytes.len() {
        return Ok(0);
    }
    charge.reserve_work(1)?;
    Ok(bytes[bytes.len() - 1 - column])
}

fn sum_column<'a, R: AmountRows<'a>>(
    rows: &R,
    asset: NativeAsset,
    credit: bool,
    column: usize,
    charge: &mut ConstructionCharge,
) -> Result<u128, ChargeFault> {
    let mut sum = 0u128;
    for index in 0..rows.row_count()? {
        charge.reserve_work(1)?;
        let row = rows.row_at(index);
        if asset_eq(row.asset, asset, charge)? && row.credit == credit {
            assert_amount_belongs_to(row, asset);
            let byte = amount_byte(row.amount, column, charge)?;
            charge.reserve_work(16)?;
            sum = sum
                .checked_add(u128::from(byte))
                .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        }
    }
    Ok(sum)
}

fn balance_ordering<'a, R: AmountRows<'a>>(
    rows: &R,
    asset: NativeAsset,
    charge: &mut ConstructionCharge,
) -> Result<Ordering, ChargeFault> {
    let mut longest = 0usize;
    for index in 0..rows.row_count()? {
        charge.reserve_work(1)?;
        let row = rows.row_at(index);
        if asset_eq(row.asset, asset, charge)? {
            longest = longest.max(row.amount.as_bytes().len());
        }
    }
    let columns = longest
        .checked_add(8)
        .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
    let mut credit_carry = 0u128;
    let mut debit_carry = 0u128;
    let mut ordering = Ordering::Equal;
    for column in 0..columns {
        let credit = sum_column(rows, asset, true, column, charge)?;
        let debit = sum_column(rows, asset, false, column, charge)?;
        // Two u128 additions, two masks and two shifts of sixteen bytes each,
        // and one result-digit comparison (´alg:bcharge:arithmetic´).
        charge.reserve_work(97)?;
        let credit = credit
            .checked_add(credit_carry)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        let debit = debit
            .checked_add(debit_carry)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        let credit_byte = (credit & 255) as u8;
        let debit_byte = (debit & 255) as u8;
        credit_carry = credit >> 8;
        debit_carry = debit >> 8;
        if credit_byte != debit_byte {
            charge.reserve_work(1)?;
            ordering = credit_byte.cmp(&debit_byte);
        }
    }
    Ok(ordering)
}

pub(crate) fn fee_ordering<'a, R: FeeRows<'a>>(
    rows: &R,
    maximum: UnsignedMagnitude<'_>,
    charge: &mut ConstructionCharge,
) -> Result<Ordering, ChargeFault> {
    let mut longest = maximum.as_bytes().len();
    for index in 0..rows.fee_count() {
        charge.reserve_work(1)?;
        let row = rows.fee_at(index);
        if row.fee {
            longest = longest.max(row.amount.as_bytes().len());
        }
    }
    let columns = longest
        .checked_add(8)
        .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
    let mut carry = 0u128;
    let mut ordering = Ordering::Equal;
    for column in 0..columns {
        let mut sum = 0u128;
        for index in 0..rows.fee_count() {
            charge.reserve_work(1)?;
            let row = rows.fee_at(index);
            if row.fee {
                let byte = amount_byte(row.amount, column, charge)?;
                charge.reserve_work(16)?;
                sum = sum
                    .checked_add(u128::from(byte))
                    .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
            }
        }
        // One u128 addition, mask and shift of sixteen bytes each, and one
        // result-digit comparison (´alg:bcharge:arithmetic´).
        charge.reserve_work(49)?;
        let total = sum
            .checked_add(carry)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        let fee_byte = (total & 255) as u8;
        carry = total >> 8;
        let ceiling_byte = amount_byte(maximum, column, charge)?;
        if fee_byte != ceiling_byte {
            charge.reserve_work(1)?;
            ordering = fee_byte.cmp(&ceiling_byte);
        }
    }
    Ok(ordering)
}

pub(crate) fn check_balance<'a, R: AmountRows<'a>>(
    rows: &R,
    charge: &mut ConstructionCharge,
) -> Result<(), AmountFault> {
    let count = rows.row_count()?;
    for index in 0..count {
        charge.reserve_work(1)?;
        let asset = rows.row_at(index).asset;
        let mut earlier = false;
        for prior in 0..index {
            charge.reserve_work(1)?;
            if asset_eq(asset, rows.row_at(prior).asset, charge)? {
                earlier = true;
                break;
            }
        }
        if earlier {
            continue;
        }
        match balance_ordering(rows, asset, charge)? {
            Ordering::Less => return Err(AmountFault::InsufficientFunds(asset)),
            Ordering::Greater => return Err(AmountFault::Surplus(asset)),
            Ordering::Equal => {}
        }
    }
    Ok(())
}
