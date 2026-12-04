//! One construction-owned account for the component (´def:bcharge:account´).

use elements_oracle::border::{Dimension, LocalCeilings, LocalUsage};

use super::checking::ComponentNeed;
use super::port::PortCallCharge;

#[derive(Clone, Debug)]
pub struct ConstructionCharge {
    ceilings: LocalCeilings,
    usage: LocalUsage,
}

#[derive(Clone, Copy)]
pub(super) struct PortReservation {
    temporary_bytes: usize,
    resident_bytes: usize,
    output_bytes: usize,
}

impl ConstructionCharge {
    pub const fn new(ceilings: LocalCeilings) -> Self {
        Self {
            ceilings,
            usage: LocalUsage {
                input_bytes: 0,
                work_units: 0,
                temporary_bytes: 0,
                temporary_high_water: 0,
                resident_bytes: 0,
                resident_high_water: 0,
                output_bytes: 0,
            },
        }
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    fn next(
        current: u64,
        amount: usize,
        ceiling: u64,
        dimension: Dimension,
    ) -> Result<u64, ComponentNeed> {
        let amount =
            u64::try_from(amount).map_err(|_| ComponentNeed::UnrepresentableCharge(dimension))?;
        let next = current
            .checked_add(amount)
            .ok_or(ComponentNeed::UnrepresentableCharge(dimension))?;
        if next > ceiling {
            Err(ComponentNeed::ExhaustedDimension(dimension))
        } else {
            Ok(next)
        }
    }

    fn previous(current: u64, amount: usize, dimension: Dimension) -> Result<u64, ComponentNeed> {
        let amount =
            u64::try_from(amount).map_err(|_| ComponentNeed::UnrepresentableCharge(dimension))?;
        current
            .checked_sub(amount)
            .ok_or(ComponentNeed::UnrepresentableCharge(dimension))
    }

    pub fn input(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.input_bytes = Self::next(
            self.usage.input_bytes,
            amount,
            self.ceilings.input_bytes,
            Dimension::InputBytes,
        )?;
        Ok(())
    }

    pub fn reserve_work(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.work_units = Self::next(
            self.usage.work_units,
            amount,
            self.ceilings.work_units,
            Dimension::WorkUnits,
        )?;
        Ok(())
    }

    pub fn reconcile_work(&mut self, reserved: usize, actual: usize) -> Result<(), ComponentNeed> {
        let unused = reserved
            .checked_sub(actual)
            .ok_or(ComponentNeed::UnrepresentableCharge(Dimension::WorkUnits))?;
        self.usage.work_units =
            Self::previous(self.usage.work_units, unused, Dimension::WorkUnits)?;
        Ok(())
    }

    pub fn reserve_temp(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.temporary_bytes = Self::next(
            self.usage.temporary_bytes,
            amount,
            self.ceilings.temporary_bytes,
            Dimension::TemporaryBytes,
        )?;
        self.usage.temporary_high_water = self
            .usage
            .temporary_high_water
            .max(self.usage.temporary_bytes);
        Ok(())
    }

    pub fn release_temp(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.temporary_bytes = Self::previous(
            self.usage.temporary_bytes,
            amount,
            Dimension::TemporaryBytes,
        )?;
        Ok(())
    }

    pub fn reserve_resident(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.resident_bytes = Self::next(
            self.usage.resident_bytes,
            amount,
            self.ceilings.resident_bytes,
            Dimension::ResidentBytes,
        )?;
        self.usage.resident_high_water = self
            .usage
            .resident_high_water
            .max(self.usage.resident_bytes);
        Ok(())
    }

    pub fn release_resident(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.resident_bytes =
            Self::previous(self.usage.resident_bytes, amount, Dimension::ResidentBytes)?;
        Ok(())
    }

    pub fn reserve_output(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.output_bytes = Self::next(
            self.usage.output_bytes,
            amount,
            self.ceilings.output_bytes,
            Dimension::OutputBytes,
        )?;
        Ok(())
    }

    pub fn release_output(&mut self, amount: usize) -> Result<(), ComponentNeed> {
        self.usage.output_bytes =
            Self::previous(self.usage.output_bytes, amount, Dimension::OutputBytes)?;
        Ok(())
    }

    pub(super) fn reserve_port(
        &mut self,
        bound: PortCallCharge,
    ) -> Result<PortReservation, ComponentNeed> {
        let input = Self::next(
            self.usage.input_bytes,
            bound.input_bytes,
            self.ceilings.input_bytes,
            Dimension::InputBytes,
        )?;
        let work = Self::next(
            self.usage.work_units,
            bound.work_units,
            self.ceilings.work_units,
            Dimension::WorkUnits,
        )?;
        let temporary = Self::next(
            self.usage.temporary_bytes,
            bound.temporary_bytes,
            self.ceilings.temporary_bytes,
            Dimension::TemporaryBytes,
        )?;
        let resident = Self::next(
            self.usage.resident_bytes,
            bound.resident_bytes,
            self.ceilings.resident_bytes,
            Dimension::ResidentBytes,
        )?;
        let output = Self::next(
            self.usage.output_bytes,
            bound.output_bytes,
            self.ceilings.output_bytes,
            Dimension::OutputBytes,
        )?;
        self.usage.input_bytes = input;
        self.usage.work_units = work;
        self.usage.temporary_bytes = temporary;
        self.usage.temporary_high_water = self.usage.temporary_high_water.max(temporary);
        self.usage.resident_bytes = resident;
        self.usage.resident_high_water = self.usage.resident_high_water.max(resident);
        self.usage.output_bytes = output;
        Ok(PortReservation {
            temporary_bytes: bound.temporary_bytes,
            resident_bytes: bound.resident_bytes,
            output_bytes: bound.output_bytes,
        })
    }

    pub(super) fn release_port(
        &mut self,
        reservation: PortReservation,
    ) -> Result<(), ComponentNeed> {
        let temporary = Self::previous(
            self.usage.temporary_bytes,
            reservation.temporary_bytes,
            Dimension::TemporaryBytes,
        )?;
        let resident = Self::previous(
            self.usage.resident_bytes,
            reservation.resident_bytes,
            Dimension::ResidentBytes,
        )?;
        let output = Self::previous(
            self.usage.output_bytes,
            reservation.output_bytes,
            Dimension::OutputBytes,
        )?;
        self.usage.temporary_bytes = temporary;
        self.usage.resident_bytes = resident;
        self.usage.output_bytes = output;
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn force_work(&mut self, work: u64) {
        self.usage.work_units = work;
    }
}
