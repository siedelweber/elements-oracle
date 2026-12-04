//! Metered consistency checking for one supplied burn component (´sig:bcheck:call´).

use core::cmp::Ordering;
use core::mem::size_of;
use core::ptr;
use elements_oracle::border::{Dimension, LocalUsage};
use elements_witness_types::NativeAsset;

use super::port::{BurnNativeTypes, BurnProducerPort, BurnReport, OutputRole, PortAdmission};
use super::values::SuppliedBurnView;
use crate::accounting::{ChargeFault, ConstructionCharge};
use crate::amounts::{
    self, AmountFault, AmountRow, AmountRows, FeeRow, FeeRows, amount_eq, asset_eq, fee_ordering,
};
#[cfg(test)]
use crate::amounts::{UnsignedMagnitude, amount_belongs_to, assert_amount_belongs_to};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportRole {
    Context,
    Placement,
    Funding,
    Candidate,
    Basis,
    Input(usize),
    Issuance(usize),
    Effect(usize),
    Output(u64),
    Change(u64),
    Fee,
    Balance(NativeAsset),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentRefused {
    NoLineagePlacement,
    ConflictingIntent,
    EmptyEffects,
    BadVersion(usize),
    InconsistentReport(ReportRole),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentNeed {
    MissingOperand,
    MissingProduction,
    MissingEvidence,
    UnsupportedNativeRepresentation,
    CarrierNotAdmitted,
    InsufficientFunds(NativeAsset),
    UnavailableChargeBound,
    ExhaustedDimension(Dimension),
    UnrepresentableCharge(Dimension),
}

pub struct ValidatedBurnIntent<'v, 'a, N: BurnNativeTypes> {
    view: &'v SuppliedBurnView<'a, N>,
}

impl<'v, 'a, N: BurnNativeTypes> ValidatedBurnIntent<'v, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedBurnView<'a, N> {
        self.view
    }
}

pub struct CheckedBurnComponent<'v, 'r, 'a, N: BurnNativeTypes> {
    view: &'v SuppliedBurnView<'a, N>,
    report: &'r BurnReport<'r, N>,
    admission: PortAdmission<'r, N::Admission>,
}

impl<'v, 'r, 'a, N: BurnNativeTypes> CheckedBurnComponent<'v, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedBurnView<'a, N> {
        self.view
    }

    pub const fn report(&self) -> &'r BurnReport<'r, N> {
        self.report
    }

    pub const fn is_admitted(&self) -> bool {
        self.admission.is_admitted()
    }
}

pub enum ComponentOutcome<'v, 'r, 'a, N: BurnNativeTypes> {
    ComponentChecked(CheckedBurnComponent<'v, 'r, 'a, N>),
    ComponentRefused(ComponentRefused),
    ComponentNeed(ComponentNeed),
}

pub struct ComponentAnswer<'v, 'r, 'a, N: BurnNativeTypes> {
    view: &'v SuppliedBurnView<'a, N>,
    usage: LocalUsage,
    outcome: ComponentOutcome<'v, 'r, 'a, N>,
}

impl<'v, 'r, 'a, N: BurnNativeTypes> ComponentAnswer<'v, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedBurnView<'a, N> {
        self.view
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    pub const fn outcome(&self) -> &ComponentOutcome<'v, 'r, 'a, N> {
        &self.outcome
    }
}

fn same_answer_grounds<N: BurnNativeTypes>(
    answer: &ComponentAnswer<'_, '_, '_, N>,
    view: &SuppliedBurnView<'_, N>,
    report: Option<&BurnReport<'_, N>>,
) -> bool {
    if !ptr::eq(answer.view, view) {
        return false;
    }
    match &answer.outcome {
        ComponentOutcome::ComponentChecked(checked) => {
            ptr::eq(checked.view, view)
                && report.is_some_and(|expected| ptr::eq(checked.report, expected))
        }
        _ => report.is_none(),
    }
}

fn make_answer<'v, 'r, 'a, N: BurnNativeTypes>(
    expected_view: &'v SuppliedBurnView<'a, N>,
    retained_view: &'v SuppliedBurnView<'a, N>,
    report: Option<&'r BurnReport<'r, N>>,
    usage: LocalUsage,
    outcome: ComponentOutcome<'v, 'r, 'a, N>,
) -> ComponentAnswer<'v, 'r, 'a, N> {
    let answer = ComponentAnswer {
        view: retained_view,
        usage,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_answer_grounds(&answer, expected_view, report));
    answer
}

enum Failure {
    Refused(ComponentRefused),
    Need(ComponentNeed),
}

impl From<ComponentNeed> for Failure {
    fn from(value: ComponentNeed) -> Self {
        Self::Need(value)
    }
}

impl From<ChargeFault> for ComponentNeed {
    fn from(value: ChargeFault) -> Self {
        match value {
            ChargeFault::ExhaustedDimension(dimension) => Self::ExhaustedDimension(dimension),
            ChargeFault::UnrepresentableCharge(dimension) => Self::UnrepresentableCharge(dimension),
        }
    }
}

impl From<ChargeFault> for Failure {
    fn from(value: ChargeFault) -> Self {
        Self::Need(value.into())
    }
}

fn inconsistent(role: ReportRole) -> Failure {
    Failure::Refused(ComponentRefused::InconsistentReport(role))
}

fn checked_add(left: usize, right: usize, dimension: Dimension) -> Result<usize, ComponentNeed> {
    left.checked_add(right)
        .ok_or(ComponentNeed::UnrepresentableCharge(dimension))
}

// The view, answer, report descriptor, account, one row descriptor, two
// u128 carries, role values and fixed scan locals fit below this sum plus
// its 512-byte call-frame margin (´alg:bcharge:lifetime´).
fn stack_bound<N: BurnNativeTypes>() -> Result<usize, ComponentNeed> {
    let sizes = [
        size_of::<SuppliedBurnView<'_, N>>(),
        size_of::<ComponentAnswer<'_, '_, '_, N>>(),
        size_of::<BurnReport<'_, N>>(),
        size_of::<ConstructionCharge>(),
        size_of::<super::port::OutputDebit<'_, N>>(),
        size_of::<u128>() * 2,
        size_of::<NativeAsset>() * 2,
        512,
    ];
    sizes.into_iter().try_fold(0usize, |n, size| {
        checked_add(n, size, Dimension::TemporaryBytes)
    })
}

pub fn check_burn_component<'v, 'r, 'a, N: BurnProducerPort>(
    view: &'v SuppliedBurnView<'a, N>,
    port: &'r mut N,
    charge: &mut ConstructionCharge,
) -> ComponentAnswer<'v, 'r, 'a, N> {
    let outcome = match stack_bound::<N>().and_then(|bound| {
        charge.reserve_temp(bound)?;
        let result = check_inner(view, port, charge);
        charge.release_temp(bound)?;
        Ok(result)
    }) {
        Ok(Ok(checked)) => ComponentOutcome::ComponentChecked(checked),
        Ok(Err(Failure::Refused(reason))) => ComponentOutcome::ComponentRefused(reason),
        Ok(Err(Failure::Need(reason))) | Err(reason) => ComponentOutcome::ComponentNeed(reason),
    };
    let report = match &outcome {
        ComponentOutcome::ComponentChecked(checked) => Some(checked.report),
        _ => None,
    };
    make_answer(view, view, report, charge.usage(), outcome)
}

fn check_inner<'v, 'r, 'a, N: BurnProducerPort>(
    view: &'v SuppliedBurnView<'a, N>,
    port: &'r mut N,
    charge: &mut ConstructionCharge,
) -> Result<CheckedBurnComponent<'v, 'r, 'a, N>, Failure> {
    let validated = intake(view, charge)?;
    charge.reserve_work(1)?;
    let bound = N::call_charge().ok_or(ComponentNeed::UnavailableChargeBound)?;
    let reservation = charge.reserve_port(bound)?;
    let result = port.report(validated.view());
    charge.release_port(reservation)?;
    let report = result?;
    check_associations(view, report, charge)?;
    check_outputs(view, report, charge)?;
    check_balance(report, charge)?;
    Ok(CheckedBurnComponent {
        view,
        report,
        admission: PortAdmission::unadmitted(),
    })
}

fn bounded_eq<T>(
    left: &T,
    right: &T,
    bound: Option<usize>,
    same: impl FnOnce(&T, &T) -> bool,
    charge: &mut ConstructionCharge,
) -> Result<bool, ComponentNeed> {
    let bound = bound.ok_or(ComponentNeed::UnavailableChargeBound)?;
    charge.reserve_work(bound)?;
    Ok(same(left, right))
}

fn version_eq(
    left: elements_oracle::border::FamilyVersion,
    right: elements_oracle::border::FamilyVersion,
    charge: &mut ConstructionCharge,
) -> Result<bool, ComponentNeed> {
    charge.reserve_work(24)?;
    Ok(left == right)
}

fn intake<'v, 'a, N: BurnNativeTypes>(
    view: &'v SuppliedBurnView<'a, N>,
    charge: &mut ConstructionCharge,
) -> Result<ValidatedBurnIntent<'v, 'a, N>, Failure> {
    charge.reserve_work(1)?;
    let base = checked_add(98, view.maximum_fee.as_bytes().len(), Dimension::InputBytes)?;
    charge.input(base)?;
    if !asset_eq(view.selected_beta, view.burn_asset, charge)? {
        return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
    }
    charge.reserve_work(1)?;
    let Some(placement) = view.placement else {
        return Err(Failure::Refused(ComponentRefused::NoLineagePlacement));
    };
    if let Some(surrounding) = view.surrounding_placement {
        charge.reserve_work(1)?;
        if !bounded_eq(
            placement,
            surrounding,
            N::placement_equality_bound(),
            N::same_placement,
            charge,
        )? {
            return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
        }
    }
    if view.effects.is_empty() {
        return Err(Failure::Refused(ComponentRefused::EmptyEffects));
    }
    for (index, effect) in view.effects.iter().enumerate() {
        charge.reserve_work(1)?;
        let bytes = checked_add(56, effect.amount.as_bytes().len(), Dimension::InputBytes)?;
        charge.input(bytes)?;
        charge.reserve_work(16)?;
        if effect.version.major != 0 || effect.version.minor != 0 {
            return Err(Failure::Refused(ComponentRefused::BadVersion(index)));
        }
    }
    for (index, input) in view.inputs.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(1)?;
        for earlier in &view.inputs[..index] {
            charge.reserve_work(1)?;
            if bounded_eq(
                input.identity,
                earlier.identity,
                N::input_equality_bound(),
                N::same_input,
                charge,
            )? {
                return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
            }
        }
    }
    for _change in view.change {
        charge.reserve_work(1)?;
        charge.input(32)?;
    }
    Ok(ValidatedBurnIntent { view })
}

fn check_associations<N: BurnNativeTypes>(
    view: &SuppliedBurnView<'_, N>,
    report: &BurnReport<'_, N>,
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    charge.reserve_work(1)?;
    if !bounded_eq(
        view.context,
        report.context,
        N::context_equality_bound(),
        N::same_context,
        charge,
    )? {
        return Err(inconsistent(ReportRole::Context));
    }
    let placement = view.placement.ok_or(ComponentNeed::MissingOperand)?;
    charge.reserve_work(1)?;
    if !bounded_eq(
        placement,
        report.placement,
        N::placement_equality_bound(),
        N::same_placement,
        charge,
    )? {
        return Err(inconsistent(ReportRole::Placement));
    }
    charge.reserve_work(1)?;
    if !bounded_eq(
        view.funding,
        report.funding,
        N::funding_equality_bound(),
        N::same_funding,
        charge,
    )? {
        return Err(inconsistent(ReportRole::Funding));
    }
    charge.reserve_work(1)?;
    if !bounded_eq(
        view.candidate,
        report.candidate,
        N::candidate_equality_bound(),
        N::same_candidate,
        charge,
    )? {
        return Err(inconsistent(ReportRole::Candidate));
    }
    charge.reserve_work(1)?;
    if !bounded_eq(
        view.basis,
        report.basis,
        N::basis_equality_bound(),
        N::same_basis,
        charge,
    )? {
        return Err(inconsistent(ReportRole::Basis));
    }
    for (index, credit) in report.input_credits.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(checked_add(
            33,
            credit.amount.as_bytes().len(),
            Dimension::InputBytes,
        )?)?;
        for earlier in &report.input_credits[..index] {
            charge.reserve_work(1)?;
            if bounded_eq(
                credit.identity,
                earlier.identity,
                N::input_equality_bound(),
                N::same_input,
                charge,
            )? {
                return Err(inconsistent(ReportRole::Input(index)));
            }
        }
        let mut found = false;
        for desired in view.inputs {
            charge.reserve_work(1)?;
            if bounded_eq(
                credit.identity,
                desired.identity,
                N::input_equality_bound(),
                N::same_input,
                charge,
            )? {
                if !bounded_eq(
                    credit.role,
                    desired.role,
                    N::input_role_equality_bound(),
                    N::same_input_role,
                    charge,
                )? {
                    return Err(inconsistent(ReportRole::Input(index)));
                }
                found = true;
            }
        }
        if !found {
            return Err(inconsistent(ReportRole::Input(index)));
        }
    }
    for (index, desired) in view.inputs.iter().enumerate() {
        let mut found = false;
        for credit in report.input_credits {
            charge.reserve_work(1)?;
            if bounded_eq(
                desired.identity,
                credit.identity,
                N::input_equality_bound(),
                N::same_input,
                charge,
            )? {
                if !bounded_eq(
                    desired.role,
                    credit.role,
                    N::input_role_equality_bound(),
                    N::same_input_role,
                    charge,
                )? {
                    return Err(inconsistent(ReportRole::Input(index)));
                }
                found = true;
            }
        }
        if !found {
            return Err(inconsistent(ReportRole::Input(index)));
        }
    }
    for (index, credit) in report.issuance_credits.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(checked_add(
            32,
            credit.amount.as_bytes().len(),
            Dimension::InputBytes,
        )?)?;
        for earlier in &report.issuance_credits[..index] {
            charge.reserve_work(1)?;
            if bounded_eq(
                credit.subject,
                earlier.subject,
                N::issuance_subject_equality_bound(),
                N::same_issuance_subject,
                charge,
            )? && asset_eq(credit.asset, earlier.asset, charge)?
            {
                return Err(inconsistent(ReportRole::Issuance(index)));
            }
        }
    }
    Ok(())
}

fn output_input_bytes<N: BurnNativeTypes>(
    output: &super::port::OutputDebit<'_, N>,
) -> Result<usize, ComponentNeed> {
    let base = checked_add(41, output.amount.as_bytes().len(), Dimension::InputBytes)?;
    match &output.role {
        OutputRole::Burn { .. } => checked_add(base, 64, Dimension::InputBytes),
        _ => Ok(base),
    }
}

fn check_outputs<N: BurnNativeTypes>(
    view: &SuppliedBurnView<'_, N>,
    report: &BurnReport<'_, N>,
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    for (index, output) in report.output_debits.iter().enumerate() {
        charge.reserve_work(1)?;
        charge.input(output_input_bytes(output)?)?;
        for earlier in &report.output_debits[..index] {
            charge.reserve_work(1)?;
            charge.reserve_work(8)?;
            if output.position == earlier.position {
                return Err(inconsistent(ReportRole::Output(output.position)));
            }
        }
        match &output.role {
            OutputRole::Burn {
                effect_index,
                token,
                version,
                ..
            } => {
                charge.reserve_work(1)?;
                let effect = view
                    .effects
                    .get(*effect_index)
                    .ok_or_else(|| inconsistent(ReportRole::Effect(*effect_index)))?;
                if !asset_eq(output.asset, view.burn_asset, charge)?
                    || !asset_eq(*token, effect.token, charge)?
                    || !version_eq(*version, effect.version, charge)?
                    || !amount_eq(output.amount, effect.amount, charge)?
                {
                    return Err(inconsistent(ReportRole::Effect(*effect_index)));
                }
            }
            OutputRole::Fee => {
                if !asset_eq(output.asset, view.fee_asset, charge)? {
                    return Err(inconsistent(ReportRole::Fee));
                }
            }
            OutputRole::Change { destination } => {
                let mut permitted = false;
                for change in view.change {
                    charge.reserve_work(1)?;
                    if asset_eq(output.asset, change.asset, charge)?
                        && bounded_eq(
                            *destination,
                            change.destination,
                            N::destination_equality_bound(),
                            N::same_destination,
                            charge,
                        )?
                    {
                        permitted = true;
                        break;
                    }
                }
                if !permitted {
                    return Err(inconsistent(ReportRole::Change(output.position)));
                }
            }
            OutputRole::Other { .. } => {}
        }
    }
    for (index, _effect) in view.effects.iter().enumerate() {
        let mut matches = 0u64;
        for output in report.output_debits {
            charge.reserve_work(1)?;
            if let OutputRole::Burn { effect_index, .. } = &output.role {
                charge.reserve_work(1)?;
                if *effect_index == index {
                    matches = matches
                        .checked_add(1)
                        .ok_or(ComponentNeed::UnrepresentableCharge(Dimension::WorkUnits))?;
                }
            }
        }
        if matches != 1 {
            return Err(inconsistent(ReportRole::Effect(index)));
        }
    }
    if fee_ordering(report, view.maximum_fee, charge)? == Ordering::Greater {
        return Err(inconsistent(ReportRole::Fee));
    }
    Ok(())
}

impl<'a, N: BurnNativeTypes> AmountRows<'a> for BurnReport<'a, N> {
    fn row_count(&self) -> Result<usize, ChargeFault> {
        let count = self
            .input_credits
            .len()
            .checked_add(self.issuance_credits.len())
            .and_then(|n| n.checked_add(self.output_debits.len()))
            .ok_or(ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        u64::try_from(count)
            .map_err(|_| ChargeFault::UnrepresentableCharge(Dimension::WorkUnits))?;
        Ok(count)
    }

    fn row_at(&self, index: usize) -> AmountRow<'a> {
        if let Some(credit) = self.input_credits.get(index) {
            return AmountRow {
                asset: credit.asset,
                amount: credit.amount,
                credit: true,
            };
        }
        let index = index - self.input_credits.len();
        if let Some(credit) = self.issuance_credits.get(index) {
            return AmountRow {
                asset: credit.asset,
                amount: credit.amount,
                credit: true,
            };
        }
        let output = &self.output_debits[index - self.issuance_credits.len()];
        AmountRow {
            asset: output.asset,
            amount: output.amount,
            credit: false,
        }
    }
}

impl<'a, N: BurnNativeTypes> FeeRows<'a> for BurnReport<'a, N> {
    fn fee_count(&self) -> usize {
        self.output_debits.len()
    }

    fn fee_at(&self, index: usize) -> FeeRow<'a> {
        let output = &self.output_debits[index];
        FeeRow {
            amount: output.amount,
            fee: matches!(&output.role, OutputRole::Fee),
        }
    }
}

fn check_balance<N: BurnNativeTypes>(
    report: &BurnReport<'_, N>,
    charge: &mut ConstructionCharge,
) -> Result<(), Failure> {
    amounts::check_balance(report, charge).map_err(|fault| match fault {
        AmountFault::Charge(fault) => Failure::Need(fault.into()),
        AmountFault::InsufficientFunds(asset) => {
            Failure::Need(ComponentNeed::InsufficientFunds(asset))
        }
        AmountFault::Surplus(asset) => inconsistent(ReportRole::Balance(asset)),
    })
}

#[cfg(test)]
mod tests;
