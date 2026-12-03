//! Per-invocation membership account (´def:rvalues:budget´) (´alg:rvalues:charge´).

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MembershipCeilings {
    pub input_bytes: u64,
    pub work_units: u64,
    pub temporary_bytes: u64,
    pub resident_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MembershipUsage {
    pub input_bytes: u64,
    pub work_units: u64,
    pub temporary_bytes: u64,
    pub temporary_high_water: u64,
    pub resident_bytes: u64,
    pub resident_high_water: u64,
    pub output_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Exhausted;

#[derive(Clone, Debug)]
pub(crate) struct MembershipBudget {
    limits: MembershipCeilings,
    usage: MembershipUsage,
}

impl MembershipBudget {
    pub(crate) const fn new(limits: MembershipCeilings) -> Self {
        Self {
            limits,
            usage: MembershipUsage {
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

    pub(crate) const fn usage(&self) -> MembershipUsage {
        self.usage
    }

    fn add(current: u64, amount: usize, ceiling: u64) -> Result<u64, Exhausted> {
        let amount = u64::try_from(amount).map_err(|_| Exhausted)?;
        let next = current.checked_add(amount).ok_or(Exhausted)?;
        if next > ceiling {
            Err(Exhausted)
        } else {
            Ok(next)
        }
    }

    pub(crate) fn charge_input_work(&mut self, input: usize, work: usize) -> Result<(), Exhausted> {
        let input_bytes = Self::add(self.usage.input_bytes, input, self.limits.input_bytes)?;
        let work_units = Self::add(self.usage.work_units, work, self.limits.work_units)?;
        self.usage.input_bytes = input_bytes;
        self.usage.work_units = work_units;
        Ok(())
    }

    pub(crate) fn work(&mut self, amount: usize) -> Result<(), Exhausted> {
        self.usage.work_units = Self::add(self.usage.work_units, amount, self.limits.work_units)?;
        Ok(())
    }

    pub(crate) fn reserve_temp(&mut self, amount: usize) -> Result<(), Exhausted> {
        self.usage.temporary_bytes = Self::add(
            self.usage.temporary_bytes,
            amount,
            self.limits.temporary_bytes,
        )?;
        self.usage.temporary_high_water = self
            .usage
            .temporary_high_water
            .max(self.usage.temporary_bytes);
        Ok(())
    }

    pub(crate) fn release_temp(&mut self, amount: usize) {
        self.usage.temporary_bytes -= u64::try_from(amount).expect("reserved amount fits u64");
    }

    pub(crate) fn reserve_resident(&mut self, amount: usize) -> Result<(), Exhausted> {
        self.usage.resident_bytes = Self::add(
            self.usage.resident_bytes,
            amount,
            self.limits.resident_bytes,
        )?;
        self.usage.resident_high_water = self
            .usage
            .resident_high_water
            .max(self.usage.resident_bytes);
        Ok(())
    }

    pub(crate) fn release_resident(&mut self, amount: usize) {
        self.usage.resident_bytes -= u64::try_from(amount).expect("reserved amount fits u64");
    }

    pub(crate) fn baseline_resident(&mut self, amount: usize) -> Result<(), Exhausted> {
        self.reserve_resident(amount)
    }
}
