//! Invocation accounting for supplied values and owned results (´def:winputs:budget´) (´alg:ftotals:account´).

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalCeilings {
    pub input_bytes: u64,
    pub work_units: u64,
    pub temporary_bytes: u64,
    pub resident_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LocalUsage {
    pub input_bytes: u64,
    pub work_units: u64,
    pub temporary_bytes: u64,
    pub temporary_high_water: u64,
    pub resident_bytes: u64,
    pub resident_high_water: u64,
    pub output_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimension {
    InputBytes,
    WorkUnits,
    TemporaryBytes,
    ResidentBytes,
    OutputBytes,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MeterFault {
    Exhausted(Dimension),
    Unrepresentable(Dimension),
}

#[derive(Clone, Debug)]
pub(crate) struct LocalBudget {
    ceilings: LocalCeilings,
    usage: LocalUsage,
}

impl LocalBudget {
    pub(crate) const fn new(ceilings: LocalCeilings) -> Self {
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

    pub(crate) const fn usage(&self) -> LocalUsage {
        self.usage
    }

    #[cfg(test)]
    pub(crate) const fn ceilings(&self) -> LocalCeilings {
        self.ceilings
    }

    fn add(
        current: u64,
        amount: usize,
        ceiling: u64,
        dimension: Dimension,
    ) -> Result<u64, MeterFault> {
        let amount = u64::try_from(amount).map_err(|_| MeterFault::Unrepresentable(dimension))?;
        let next = current
            .checked_add(amount)
            .ok_or(MeterFault::Unrepresentable(dimension))?;
        if next > ceiling {
            Err(MeterFault::Exhausted(dimension))
        } else {
            Ok(next)
        }
    }

    pub(crate) fn input(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.usage.input_bytes = Self::add(
            self.usage.input_bytes,
            amount,
            self.ceilings.input_bytes,
            Dimension::InputBytes,
        )?;
        Ok(())
    }

    pub(crate) fn reserve_work(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.usage.work_units = Self::add(
            self.usage.work_units,
            amount,
            self.ceilings.work_units,
            Dimension::WorkUnits,
        )?;
        Ok(())
    }

    pub(crate) fn reconcile_work(&mut self, reserved: usize, actual: usize) {
        let unused = reserved
            .checked_sub(actual)
            .expect("actual work exceeds reservation");
        let unused = u64::try_from(unused).expect("reserved work fits u64");
        self.usage.work_units = self
            .usage
            .work_units
            .checked_sub(unused)
            .expect("work release exceeds reservation");
    }

    pub(crate) fn reserve_temp(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.usage.temporary_bytes = Self::add(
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

    pub(crate) fn release_temp(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("reserved amount fits u64");
        self.usage.temporary_bytes = self
            .usage
            .temporary_bytes
            .checked_sub(amount)
            .expect("temporary release exceeds reservation");
    }

    pub(crate) fn reserve_resident(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.usage.resident_bytes = Self::add(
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

    pub(crate) fn release_resident(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("reserved amount fits u64");
        self.usage.resident_bytes = self
            .usage
            .resident_bytes
            .checked_sub(amount)
            .expect("resident release exceeds reservation");
    }

    pub(crate) fn transfer_temp_to_resident(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.reserve_resident(amount)?;
        self.release_temp(amount);
        Ok(())
    }

    pub(crate) fn reserve_output(&mut self, amount: usize) -> Result<(), MeterFault> {
        self.usage.output_bytes = Self::add(
            self.usage.output_bytes,
            amount,
            self.ceilings.output_bytes,
            Dimension::OutputBytes,
        )?;
        Ok(())
    }

    #[allow(dead_code)] // The private writer only emits on success (´alg:ftotals:account´).
    pub(crate) fn release_output(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("reserved amount fits u64");
        self.usage.output_bytes = self
            .usage
            .output_bytes
            .checked_sub(amount)
            .expect("output release exceeds reservation");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::{
        Family, FamilyFields, FamilyObservation, LocalOutcome, LocalRequest, LocalValue, Query,
        Unable, candidate, qualify, qualify_with_budget,
    };
    use elements_witness_types::TransactionId;

    /// ´test:unit:meter-keeps-exhaustion-separate´
    #[test]
    fn meter_keeps_exhaustion_separate() {
        // (´verif:winputs:meter´)
        let basis = ();
        let request = LocalRequest {
            basis: &basis,
            transaction: TransactionId::from_bytes([1; 32]),
            output_subject: None,
            output_fields: None,
            issuance_fields: None,
            family_observation: Some(FamilyObservation::FamilyFields(FamilyFields {
                family: Family::Marker,
                major: 0,
                minor: 0,
                patch: 0,
                value: [0; 32],
            })),
            query: Query::FamilyVersion,
        };
        let generous = LocalCeilings {
            input_bytes: u64::MAX,
            work_units: u64::MAX,
            temporary_bytes: u64::MAX,
            resident_bytes: u64::MAX,
            output_bytes: u64::MAX,
        };
        assert_eq!(
            qualify(&request, generous).outcome(),
            LocalOutcome::Known(LocalValue::Bool(true))
        );
        let no_work = LocalCeilings {
            work_units: 0,
            ..generous
        };
        assert_eq!(
            qualify(&request, no_work).outcome(),
            LocalOutcome::Unable(Unable::ExhaustedDimension(Dimension::WorkUnits))
        );

        let mut overflow = LocalBudget::new(generous);
        overflow.usage.work_units = u64::MAX;
        assert_eq!(
            qualify_with_budget(&request, overflow).outcome(),
            LocalOutcome::Unable(Unable::UnrepresentableCharge(Dimension::WorkUnits))
        );

        let mut mismatch = LocalBudget::new(generous);
        assert_eq!(
            candidate(&[0x01, 0x4c, 0x0b, 0xa3], &mut mismatch),
            Ok(false)
        );
        assert_eq!(mismatch.usage().work_units, 1);
    }

    /// ´test:unit:owned-reservations-survive-composition´
    #[test]
    fn owned_reservations_survive_composition() {
        // (´verif:ftotals:account´)
        let mut budget = LocalBudget::new(LocalCeilings {
            input_bytes: 10,
            work_units: 10,
            temporary_bytes: 16,
            resident_bytes: 8,
            output_bytes: 4,
        });
        budget.input(6).unwrap();
        budget.reserve_work(6).unwrap();
        budget.reserve_temp(8).unwrap();
        budget.transfer_temp_to_resident(8).unwrap();
        assert_eq!(budget.usage().temporary_bytes, 0);
        assert_eq!(budget.usage().temporary_high_water, 8);
        assert_eq!(budget.usage().resident_bytes, 8);
        assert_eq!(budget.usage().resident_high_water, 8);
        assert_eq!(
            budget.reserve_resident(1),
            Err(MeterFault::Exhausted(Dimension::ResidentBytes))
        );
        budget.reserve_output(4).unwrap();
        assert_eq!(
            budget.reserve_output(1),
            Err(MeterFault::Exhausted(Dimension::OutputBytes))
        );
        budget.release_output(4);
        budget.release_resident(8);
        assert_eq!(budget.usage().resident_bytes, 0);
        assert_eq!(
            budget.input(5),
            Err(MeterFault::Exhausted(Dimension::InputBytes))
        );
        assert_eq!(
            budget.reserve_work(5),
            Err(MeterFault::Exhausted(Dimension::WorkUnits))
        );
        budget.reserve_work(4).unwrap();
        assert_eq!(budget.usage().work_units, 10);
        budget.usage.work_units = u64::MAX;
        assert_eq!(
            budget.reserve_work(1),
            Err(MeterFault::Unrepresentable(Dimension::WorkUnits))
        );
    }
}
