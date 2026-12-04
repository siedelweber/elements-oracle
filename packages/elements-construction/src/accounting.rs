//! One construction-owned account for components (´def:bcharge:account´) (´constr:lccharge:shared´).

use elements_oracle::border::{Dimension, LocalCeilings, LocalUsage};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChargeFault {
    ExhaustedDimension(Dimension),
    UnrepresentableCharge(Dimension),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ConstructionCallCharge {
    pub input_bytes: usize,
    pub work_units: usize,
    pub temporary_bytes: usize,
    pub resident_bytes: usize,
    pub output_bytes: usize,
}

#[derive(Clone, Debug)]
pub struct ConstructionCharge {
    ceilings: LocalCeilings,
    usage: LocalUsage,
}

#[derive(Clone, Copy)]
pub(crate) struct PortReservation {
    temporary_bytes: usize,
    resident_bytes: usize,
    output_bytes: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct ChildReservation {
    ceilings: LocalCeilings,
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

    pub const fn ceilings(&self) -> LocalCeilings {
        self.ceilings
    }

    fn next_u64(
        current: u64,
        amount: u64,
        ceiling: u64,
        dimension: Dimension,
    ) -> Result<u64, ChargeFault> {
        let next = current
            .checked_add(amount)
            .ok_or(ChargeFault::UnrepresentableCharge(dimension))?;
        if next > ceiling {
            Err(ChargeFault::ExhaustedDimension(dimension))
        } else {
            Ok(next)
        }
    }

    // Reserve all dimensions before a public child call (´alg:lccharge:warrant´).
    pub(crate) fn reserve_child(
        &mut self,
        child: LocalCeilings,
    ) -> Result<ChildReservation, ChargeFault> {
        let input = Self::next_u64(
            self.usage.input_bytes,
            child.input_bytes,
            self.ceilings.input_bytes,
            Dimension::InputBytes,
        )?;
        let work = Self::next_u64(
            self.usage.work_units,
            child.work_units,
            self.ceilings.work_units,
            Dimension::WorkUnits,
        )?;
        let temp = Self::next_u64(
            self.usage.temporary_bytes,
            child.temporary_bytes,
            self.ceilings.temporary_bytes,
            Dimension::TemporaryBytes,
        )?;
        let resident = Self::next_u64(
            self.usage.resident_bytes,
            child.resident_bytes,
            self.ceilings.resident_bytes,
            Dimension::ResidentBytes,
        )?;
        let output = Self::next_u64(
            self.usage.output_bytes,
            child.output_bytes,
            self.ceilings.output_bytes,
            Dimension::OutputBytes,
        )?;
        self.usage.input_bytes = input;
        self.usage.work_units = work;
        self.usage.temporary_bytes = temp;
        self.usage.temporary_high_water = self.usage.temporary_high_water.max(temp);
        self.usage.resident_bytes = resident;
        self.usage.resident_high_water = self.usage.resident_high_water.max(resident);
        self.usage.output_bytes = output;
        Ok(ChildReservation { ceilings: child })
    }

    // Validate the complete child report before returning any reservation (´alg:lccharge:reconcile´).
    pub(crate) fn reconcile_child(
        &mut self,
        reservation: ChildReservation,
        used: LocalUsage,
    ) -> Result<(), ChargeFault> {
        let c = reservation.ceilings;
        let valid = used.input_bytes <= c.input_bytes
            && used.work_units <= c.work_units
            && used.temporary_bytes <= used.temporary_high_water
            && used.temporary_high_water <= c.temporary_bytes
            && used.resident_bytes <= used.resident_high_water
            && used.resident_high_water <= c.resident_bytes
            && used.output_bytes <= c.output_bytes;
        if !valid {
            return Err(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits));
        }
        let input = self
            .usage
            .input_bytes
            .checked_sub(c.input_bytes - used.input_bytes)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::InputBytes))?;
        let work = self
            .usage
            .work_units
            .checked_sub(c.work_units - used.work_units)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        let temp = self
            .usage
            .temporary_bytes
            .checked_sub(c.temporary_bytes - used.temporary_bytes)
            .ok_or(ChargeFault::UnrepresentableCharge(
                Dimension::TemporaryBytes,
            ))?;
        let resident = self
            .usage
            .resident_bytes
            .checked_sub(c.resident_bytes - used.resident_bytes)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::ResidentBytes))?;
        let output = self
            .usage
            .output_bytes
            .checked_sub(c.output_bytes - used.output_bytes)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::OutputBytes))?;
        self.usage.input_bytes = input;
        self.usage.work_units = work;
        self.usage.temporary_bytes = temp;
        self.usage.resident_bytes = resident;
        self.usage.output_bytes = output;
        Ok(())
    }

    fn next(
        current: u64,
        amount: usize,
        ceiling: u64,
        dimension: Dimension,
    ) -> Result<u64, ChargeFault> {
        let amount =
            u64::try_from(amount).map_err(|_| ChargeFault::UnrepresentableCharge(dimension))?;
        let next = current
            .checked_add(amount)
            .ok_or(ChargeFault::UnrepresentableCharge(dimension))?;
        if next > ceiling {
            Err(ChargeFault::ExhaustedDimension(dimension))
        } else {
            Ok(next)
        }
    }

    fn previous(current: u64, amount: usize, dimension: Dimension) -> Result<u64, ChargeFault> {
        let amount =
            u64::try_from(amount).map_err(|_| ChargeFault::UnrepresentableCharge(dimension))?;
        current
            .checked_sub(amount)
            .ok_or(ChargeFault::UnrepresentableCharge(dimension))
    }

    pub fn input(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.input_bytes = Self::next(
            self.usage.input_bytes,
            amount,
            self.ceilings.input_bytes,
            Dimension::InputBytes,
        )?;
        Ok(())
    }

    pub fn reserve_work(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.work_units = Self::next(
            self.usage.work_units,
            amount,
            self.ceilings.work_units,
            Dimension::WorkUnits,
        )?;
        Ok(())
    }

    pub fn reconcile_work(&mut self, reserved: usize, actual: usize) -> Result<(), ChargeFault> {
        let unused = reserved
            .checked_sub(actual)
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        self.usage.work_units =
            Self::previous(self.usage.work_units, unused, Dimension::WorkUnits)?;
        Ok(())
    }

    pub fn reserve_temp(&mut self, amount: usize) -> Result<(), ChargeFault> {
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

    pub fn release_temp(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.temporary_bytes = Self::previous(
            self.usage.temporary_bytes,
            amount,
            Dimension::TemporaryBytes,
        )?;
        Ok(())
    }

    pub fn reserve_resident(&mut self, amount: usize) -> Result<(), ChargeFault> {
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

    pub fn release_resident(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.resident_bytes =
            Self::previous(self.usage.resident_bytes, amount, Dimension::ResidentBytes)?;
        Ok(())
    }

    pub fn reserve_output(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.output_bytes = Self::next(
            self.usage.output_bytes,
            amount,
            self.ceilings.output_bytes,
            Dimension::OutputBytes,
        )?;
        Ok(())
    }

    pub fn release_output(&mut self, amount: usize) -> Result<(), ChargeFault> {
        self.usage.output_bytes =
            Self::previous(self.usage.output_bytes, amount, Dimension::OutputBytes)?;
        Ok(())
    }

    pub(crate) fn reserve_port(
        &mut self,
        bound: ConstructionCallCharge,
    ) -> Result<PortReservation, ChargeFault> {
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

    pub(crate) fn release_port(&mut self, reservation: PortReservation) -> Result<(), ChargeFault> {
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
    pub(crate) fn force_work(&mut self, work: u64) {
        self.usage.work_units = work;
    }
}
