//! Consistency checking for one supplied burn component (´sig:bcheck:call´).

use core::cmp::Ordering;
use core::ptr;
use elements_witness_types::NativeAsset;

use super::port::{BurnNativeTypes, BurnProducerPort, BurnReport, OutputRole, PortAdmission};
use super::values::SuppliedBurnView;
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
    outcome: ComponentOutcome<'v, 'r, 'a, N>,
}

impl<'v, 'r, 'a, N: BurnNativeTypes> ComponentAnswer<'v, 'r, 'a, N> {
    pub const fn view(&self) -> &'v SuppliedBurnView<'a, N> {
        self.view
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
    outcome: ComponentOutcome<'v, 'r, 'a, N>,
) -> ComponentAnswer<'v, 'r, 'a, N> {
    let answer = ComponentAnswer {
        view: retained_view,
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

fn inconsistent(role: ReportRole) -> Failure {
    Failure::Refused(ComponentRefused::InconsistentReport(role))
}

pub fn check_burn_component<'v, 'r, 'a, N: BurnProducerPort>(
    view: &'v SuppliedBurnView<'a, N>,
    port: &'r mut N,
) -> ComponentAnswer<'v, 'r, 'a, N> {
    let outcome = match check_inner(view, port) {
        Ok(checked) => ComponentOutcome::ComponentChecked(checked),
        Err(Failure::Refused(reason)) => ComponentOutcome::ComponentRefused(reason),
        Err(Failure::Need(reason)) => ComponentOutcome::ComponentNeed(reason),
    };
    let report = match &outcome {
        ComponentOutcome::ComponentChecked(checked) => Some(checked.report),
        _ => None,
    };
    make_answer(view, view, report, outcome)
}

fn check_inner<'v, 'r, 'a, N: BurnProducerPort>(
    view: &'v SuppliedBurnView<'a, N>,
    port: &'r mut N,
) -> Result<CheckedBurnComponent<'v, 'r, 'a, N>, Failure> {
    let validated = intake(view)?;
    let report = port.report(validated.view())?;
    check_associations(view, report)?;
    check_outputs(view, report)?;
    check_balance(report)?;
    Ok(CheckedBurnComponent {
        view,
        report,
        admission: PortAdmission::unadmitted(),
    })
}

fn bounded_eq<T>(left: &T, right: &T, same: impl FnOnce(&T, &T) -> bool) -> bool {
    same(left, right)
}
fn version_eq(
    left: elements_oracle::border::FamilyVersion,
    right: elements_oracle::border::FamilyVersion,
) -> bool {
    left == right
}

fn intake<'v, 'a, N: BurnNativeTypes>(
    view: &'v SuppliedBurnView<'a, N>,
) -> Result<ValidatedBurnIntent<'v, 'a, N>, Failure> {
    if !asset_eq(view.selected_beta, view.burn_asset) {
        return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
    }
    let Some(placement) = view.placement else {
        return Err(Failure::Refused(ComponentRefused::NoLineagePlacement));
    };
    if let Some(surrounding) = view.surrounding_placement
        && !bounded_eq(placement, surrounding, N::same_placement)
    {
        return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
    }
    if view.effects.is_empty() {
        return Err(Failure::Refused(ComponentRefused::EmptyEffects));
    }
    for (index, effect) in view.effects.iter().enumerate() {
        if effect.version.major != 0 || effect.version.minor != 0 {
            return Err(Failure::Refused(ComponentRefused::BadVersion(index)));
        }
    }
    for (index, input) in view.inputs.iter().enumerate() {
        for earlier in &view.inputs[..index] {
            if bounded_eq(input.identity, earlier.identity, N::same_input) {
                return Err(Failure::Refused(ComponentRefused::ConflictingIntent));
            }
        }
    }
    Ok(ValidatedBurnIntent { view })
}

fn check_associations<N: BurnNativeTypes>(
    view: &SuppliedBurnView<'_, N>,
    report: &BurnReport<'_, N>,
) -> Result<(), Failure> {
    if !bounded_eq(view.context, report.context, N::same_context) {
        return Err(inconsistent(ReportRole::Context));
    }
    let placement = view.placement.ok_or(ComponentNeed::MissingOperand)?;
    if !bounded_eq(placement, report.placement, N::same_placement) {
        return Err(inconsistent(ReportRole::Placement));
    }
    if !bounded_eq(view.funding, report.funding, N::same_funding) {
        return Err(inconsistent(ReportRole::Funding));
    }
    if !bounded_eq(view.candidate, report.candidate, N::same_candidate) {
        return Err(inconsistent(ReportRole::Candidate));
    }
    if !bounded_eq(view.basis, report.basis, N::same_basis) {
        return Err(inconsistent(ReportRole::Basis));
    }
    for (index, credit) in report.input_credits.iter().enumerate() {
        for earlier in &report.input_credits[..index] {
            if bounded_eq(credit.identity, earlier.identity, N::same_input) {
                return Err(inconsistent(ReportRole::Input(index)));
            }
        }
        let mut found = false;
        for desired in view.inputs {
            if bounded_eq(credit.identity, desired.identity, N::same_input) {
                if !bounded_eq(credit.role, desired.role, N::same_input_role) {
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
            if bounded_eq(desired.identity, credit.identity, N::same_input) {
                if !bounded_eq(desired.role, credit.role, N::same_input_role) {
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
        for earlier in &report.issuance_credits[..index] {
            if bounded_eq(credit.subject, earlier.subject, N::same_issuance_subject)
                && asset_eq(credit.asset, earlier.asset)
            {
                return Err(inconsistent(ReportRole::Issuance(index)));
            }
        }
    }
    Ok(())
}

fn check_outputs<N: BurnNativeTypes>(
    view: &SuppliedBurnView<'_, N>,
    report: &BurnReport<'_, N>,
) -> Result<(), Failure> {
    for (index, output) in report.output_debits.iter().enumerate() {
        for earlier in &report.output_debits[..index] {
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
                let effect = view
                    .effects
                    .get(*effect_index)
                    .ok_or_else(|| inconsistent(ReportRole::Effect(*effect_index)))?;
                if !asset_eq(output.asset, view.burn_asset)
                    || !asset_eq(*token, effect.token)
                    || !version_eq(*version, effect.version)
                    || !amount_eq(output.amount, effect.amount)
                {
                    return Err(inconsistent(ReportRole::Effect(*effect_index)));
                }
            }
            OutputRole::Fee => {
                if !asset_eq(output.asset, view.fee_asset) {
                    return Err(inconsistent(ReportRole::Fee));
                }
            }
            OutputRole::Change { destination } => {
                let mut permitted = false;
                for change in view.change {
                    if asset_eq(output.asset, change.asset)
                        && bounded_eq(*destination, change.destination, N::same_destination)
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
        let mut matches = 0usize;
        for output in report.output_debits {
            if let OutputRole::Burn { effect_index, .. } = &output.role
                && *effect_index == index
            {
                matches += 1;
            }
        }
        if matches != 1 {
            return Err(inconsistent(ReportRole::Effect(index)));
        }
    }
    if fee_ordering(report, view.maximum_fee) == Ordering::Greater {
        return Err(inconsistent(ReportRole::Fee));
    }
    Ok(())
}

impl<'a, N: BurnNativeTypes> AmountRows<'a> for BurnReport<'a, N> {
    fn row_count(&self) -> u128 {
        self.input_credits.len() as u128
            + self.issuance_credits.len() as u128
            + self.output_debits.len() as u128
    }

    fn row_at(&self, index: u128) -> AmountRow<'a> {
        if index < self.input_credits.len() as u128 {
            let credit = &self.input_credits[index as usize];
            return AmountRow {
                asset: credit.asset,
                amount: credit.amount,
                credit: true,
            };
        }
        let index = index - self.input_credits.len() as u128;
        if index < self.issuance_credits.len() as u128 {
            let credit = &self.issuance_credits[index as usize];
            return AmountRow {
                asset: credit.asset,
                amount: credit.amount,
                credit: true,
            };
        }
        let output = &self.output_debits[(index - self.issuance_credits.len() as u128) as usize];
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

fn check_balance<N: BurnNativeTypes>(report: &BurnReport<'_, N>) -> Result<(), Failure> {
    amounts::check_balance(report).map_err(|fault| match fault {
        AmountFault::InsufficientFunds(asset) => {
            Failure::Need(ComponentNeed::InsufficientFunds(asset))
        }
        AmountFault::Surplus(asset) => inconsistent(ReportRole::Balance(asset)),
    })
}

#[cfg(test)]
mod tests;
