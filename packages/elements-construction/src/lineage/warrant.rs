//! Metered parent reservation for the public warrant check (´sig:lccharge:warrant´).

use core::mem::size_of;
use elements_oracle::border::{
    ChargeReason, LocalCeilings, WarrantAnswer, WarrantRequest, check_realization_use,
};

use crate::accounting::ConstructionCharge;

use super::checking::LineageNeed;
use super::port::LineageProducerPort;

pub fn check_lineage_warrant<'r, 'a, N: LineageProducerPort>(
    request: &'r WarrantRequest<'a, N>,
    adapter: &mut N,
    child: LocalCeilings,
    charge: &mut ConstructionCharge,
) -> Result<WarrantAnswer<'r, 'a, N>, LineageNeed> {
    charge.reserve_work(1)?;
    let layout = size_of::<WarrantAnswer<'_, '_, N>>()
        .checked_add(size_of::<WarrantRequest<'_, N>>())
        .and_then(|n| n.checked_add(128))
        .ok_or(LineageNeed::UnrepresentableCharge(
            elements_oracle::border::Dimension::TemporaryBytes,
        ))?;
    charge.reserve_temp(layout)?;
    let outcome = (|| {
        let reservation = charge.reserve_child(child)?;
        let answer = check_realization_use(request, adapter, child);
        charge.reconcile_child(reservation, answer.usage())?;
        Ok(answer)
    })();
    charge.release_temp(layout)?;
    outcome
}

pub(crate) fn warrant_allowance(
    dimension: elements_oracle::border::Dimension,
    reason: ChargeReason,
) -> LineageNeed {
    LineageNeed::WarrantAllowance { dimension, reason }
}
