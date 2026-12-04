//! Metered ordered checks of supplied request fields (´alg:richeck:intake´).

use core::mem::size_of;

use elements_oracle::border::Dimension;
use elements_witness_types::OutputSubject;

use crate::accounting::{ChargeFault, ConstructionCharge};
use crate::amounts::{amount_eq, asset_eq, is_positive};

use super::values::{
    ChangeView, CommonIntentView, ConstructionNativeTypes, DeclarationIntentView,
    DeclarationPlacementView, Field, FundingView, IntersectionView, PlacementView,
    RequestIntakeAnswer, RequestIntakeNeed, RequestIntakeRefusal, RequestView, Role,
    RoleOccurrence, StoredOutcome, SuppliedDeclarationView, SuppliedIssuanceView,
    SuppliedMovementView, ValidatedRequestIntent,
};

enum CheckError {
    Refused(RequestIntakeRefusal),
    Need(RequestIntakeNeed),
}

impl From<ChargeFault> for CheckError {
    fn from(fault: ChargeFault) -> Self {
        let dimension = match fault {
            ChargeFault::ExhaustedDimension(dimension)
            | ChargeFault::UnrepresentableCharge(dimension) => dimension,
        };
        Self::Need(RequestIntakeNeed::AllowanceSpent(dimension, fault))
    }
}

type Checked<T> = Result<T, CheckError>;

fn work(charge: &mut ConstructionCharge, units: usize) -> Checked<()> {
    charge.reserve_work(units).map_err(Into::into)
}

fn input(charge: &mut ConstructionCharge, bytes: usize) -> Checked<()> {
    charge.input(bytes).map_err(Into::into)
}

fn visit(charge: &mut ConstructionCharge, bytes: usize) -> Checked<()> {
    work(charge, 1)?;
    input(charge, bytes)
}

fn require<T>(charge: &mut ConstructionCharge, value: Option<T>, field: Field) -> Checked<T> {
    visit(charge, 1)?;
    value.ok_or(CheckError::Need(RequestIntakeNeed::MissingOperand(field)))
}

fn fail(field: Field) -> CheckError {
    CheckError::Refused(RequestIntakeRefusal::InvalidIntent(field))
}

struct Present<'a, N: ConstructionNativeTypes> {
    primary: OutputSubject,
    primary_role: Role,
    funding: &'a FundingView<'a, N>,
    declaration: Option<&'a DeclarationIntentView>,
    intersection: Option<&'a IntersectionView<'a, N>>,
}

fn funding_presence<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    funding: Option<&'a FundingView<'a, N>>,
) -> Checked<&'a FundingView<'a, N>> {
    let funding = require(charge, funding, Field::Funding)?;
    require(charge, funding.association, Field::Funding)?;
    require(charge, funding.inputs, Field::FundingInputs)?;
    let fee_asset = require(charge, funding.fee_asset, Field::FeeAsset)?;
    visit(charge, 32)?;
    let maximum = require(charge, funding.maximum_fee, Field::MaximumFee)?;
    visit(charge, maximum.as_bytes().len())?;
    let change = require(charge, funding.change, Field::Change)?;
    for (index, row) in change.iter().enumerate() {
        visit(charge, 1)?;
        let asset = require(charge, row.asset, Field::ChangeAsset(index))?;
        visit(charge, asset.as_bytes().len())?;
        require(charge, row.destination, Field::ChangeDestination(index))?;
    }
    let _ = fee_asset;
    Ok(funding)
}

fn common_presence<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    common: &'a CommonIntentView<'a, N>,
    primary: Option<OutputSubject>,
    primary_field: Field,
    primary_role: Role,
    rest: impl FnOnce(&mut ConstructionCharge) -> Checked<()>,
) -> Checked<Present<'a, N>> {
    require(charge, common.context, Field::Context)?;
    let primary = require(charge, primary, primary_field)?;
    visit(charge, 40)?;
    require(charge, common.destination, Field::Destination)?;
    rest(charge)?;
    let funding = funding_presence(charge, common.funding)?;
    let placement = require(charge, common.placement.as_ref(), Field::Placement)?;
    visit(charge, 1)?;
    let intersection = match placement {
        PlacementView::OutsideLineage => None,
        PlacementView::Intersection(value) => Some(require(charge, *value, Field::Intersection)?),
    };
    visit(charge, 1)?;
    Ok(Present {
        primary,
        primary_role,
        funding,
        declaration: common.declaration,
        intersection,
    })
}

fn presence<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    view: &RequestView<'a, N>,
) -> Checked<Present<'a, N>> {
    match view {
        RequestView::Issuance(view) => common_presence(
            charge,
            &view.common,
            view.issuing,
            Field::Issuing,
            Role::Issuing,
            |charge| {
                require(charge, view.contract_field, Field::ContractField)?;
                Ok(())
            },
        ),
        RequestView::Movement(view) => common_presence(
            charge,
            &view.common,
            view.unit,
            Field::Unit,
            Role::Unit,
            |charge| {
                require(charge, view.asset, Field::Asset)?;
                visit(charge, 32)?;
                require(charge, view.issuance, Field::Issuance)?;
                visit(charge, 32)?;
                Ok(())
            },
        ),
        RequestView::Declaration(view) => {
            require(charge, view.context, Field::Context)?;
            visit(charge, 1)?;
            let (primary, primary_role) = match &view.placement {
                DeclarationPlacementView::AtIssuance {
                    intent,
                    issuing,
                    contract_field,
                    destination,
                } => {
                    let primary = require(charge, *issuing, Field::Issuing)?;
                    visit(charge, 40)?;
                    require(charge, *destination, Field::Destination)?;
                    require(charge, *intent, Field::Issuance)?;
                    require(charge, *contract_field, Field::ContractField)?;
                    (primary, Role::Issuing)
                }
                DeclarationPlacementView::OnPath {
                    asset,
                    issuance,
                    unit,
                    destination,
                } => {
                    let primary = require(charge, *unit, Field::Unit)?;
                    visit(charge, 40)?;
                    require(charge, *destination, Field::Destination)?;
                    require(charge, *asset, Field::Asset)?;
                    visit(charge, 32)?;
                    require(charge, *issuance, Field::Issuance)?;
                    visit(charge, 32)?;
                    (primary, Role::Unit)
                }
            };
            let funding = funding_presence(charge, view.funding)?;
            Ok(Present {
                primary,
                primary_role,
                funding,
                declaration: None,
                intersection: None,
            })
        }
    }
}

fn version<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    view: &RequestView<'a, N>,
    present: &Present<'a, N>,
) -> Checked<()> {
    let selected_version = match view {
        RequestView::Declaration(view) => {
            require(charge, view.word, Field::DeclarationWord)?;
            Some(require(charge, view.version, Field::DeclarationVersion)?)
        }
        _ => match present.declaration {
            Some(declaration) => {
                require(charge, declaration.word, Field::DeclarationWord)?;
                Some(require(
                    charge,
                    declaration.version,
                    Field::DeclarationVersion,
                )?)
            }
            None => None,
        },
    };
    if let Some(version) = selected_version {
        for component in [version.major, version.minor, version.patch] {
            visit(charge, 8)?;
            work(charge, 8)?;
            if component != 0 {
                return Err(CheckError::Refused(RequestIntakeRefusal::BadVersion));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Occurrence {
    subject: OutputSubject,
    role: RoleOccurrence,
}

fn compare(
    charge: &mut ConstructionCharge,
    previous: Occurrence,
    current: Occurrence,
) -> Checked<()> {
    work(charge, 40)?;
    if previous.subject == current.subject {
        Err(CheckError::Refused(
            RequestIntakeRefusal::ConflictingInputs(previous.role, current.role),
        ))
    } else {
        Ok(())
    }
}

fn compare_list(
    charge: &mut ConstructionCharge,
    previous: &[OutputSubject],
    role: Role,
    current: Occurrence,
) -> Checked<()> {
    for (index, subject) in previous.iter().enumerate() {
        compare(
            charge,
            Occurrence {
                subject: *subject,
                role: RoleOccurrence { role, index },
            },
            current,
        )?;
    }
    Ok(())
}

fn roles<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    present: &Present<'a, N>,
) -> Checked<()> {
    let primary = Occurrence {
        subject: present.primary,
        role: RoleOccurrence {
            role: present.primary_role,
            index: 0,
        },
    };
    visit(charge, 0)?;
    let funding =
        present
            .funding
            .inputs
            .ok_or(CheckError::Need(RequestIntakeNeed::MissingOperand(
                Field::FundingInputs,
            )))?;
    for (index, subject) in funding.iter().enumerate() {
        visit(charge, 40)?;
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Funding,
                index,
            },
        };
        compare(charge, primary, current)?;
        compare_list(charge, &funding[..index], Role::Funding, current)?;
    }
    let Some(intersection) = present.intersection else {
        return Ok(());
    };
    let handles = require(charge, intersection.handles, Field::HandleInputs)?;
    for (index, subject) in handles.iter().enumerate() {
        visit(charge, 40)?;
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Handle,
                index,
            },
        };
        compare(charge, primary, current)?;
        compare_list(charge, funding, Role::Funding, current)?;
        compare_list(charge, &handles[..index], Role::Handle, current)?;
    }
    let sources = require(charge, intersection.sources, Field::SourceInputs)?;
    for (index, subject) in sources.iter().enumerate() {
        visit(charge, 40)?;
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Source,
                index,
            },
        };
        compare(charge, primary, current)?;
        compare_list(charge, funding, Role::Funding, current)?;
        compare_list(charge, handles, Role::Handle, current)?;
        compare_list(charge, &sources[..index], Role::Source, current)?;
    }
    Ok(())
}

fn changes<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    rows: Option<&'a [ChangeView<'a, N>]>,
) -> Checked<&'a [ChangeView<'a, N>]> {
    require(charge, rows, Field::Surplus)
}

fn intersection<'a, N: ConstructionNativeTypes>(
    charge: &mut ConstructionCharge,
    present: &Present<'a, N>,
) -> Checked<()> {
    let Some(intersection) = present.intersection else {
        return Ok(());
    };
    require(charge, intersection.intent, Field::LineageIntent)?;
    require(charge, intersection.constants, Field::LineageConstants)?;
    let selected = require(charge, intersection.selected_asset, Field::SelectedAsset)?;
    visit(charge, 32)?;
    let requested = require(charge, intersection.requested_asset, Field::RequestedAsset)?;
    visit(charge, 32)?;
    let fixed = require(charge, intersection.fixed_deposit, Field::FixedDeposit)?;
    visit(charge, fixed.as_bytes().len())?;
    let requested_deposit = require(
        charge,
        intersection.requested_deposit,
        Field::RequestedDeposit,
    )?;
    visit(charge, requested_deposit.as_bytes().len())?;
    let surplus = changes(charge, intersection.surplus)?;
    for (index, row) in surplus.iter().enumerate() {
        visit(charge, 1)?;
        let asset = require(charge, row.asset, Field::SurplusAsset(index))?;
        visit(charge, asset.as_bytes().len())?;
        require(charge, row.destination, Field::SurplusDestination(index))?;
    }
    if !asset_eq(selected, requested, charge)? {
        return Err(fail(Field::RequestedAsset));
    }
    if !is_positive(fixed, charge)? {
        return Err(fail(Field::FixedDeposit));
    }
    if !amount_eq(fixed, requested_deposit, charge)? {
        return Err(fail(Field::RequestedDeposit));
    }
    Ok(())
}

fn check<'a, N: ConstructionNativeTypes>(
    view: RequestView<'a, N>,
    charge: &mut ConstructionCharge,
) -> RequestIntakeAnswer<'a, N> {
    // The view, answer and scan state plus a 512-byte call-frame margin bound the nonallocating layout (´alg:richeck:account´).
    let layout = size_of::<RequestIntakeAnswer<'a, N>>()
        .checked_add(size_of::<Present<'a, N>>())
        .and_then(|n| n.checked_add(size_of::<Occurrence>()))
        .and_then(|n| n.checked_add(size_of::<RequestView<'a, N>>()))
        .and_then(|n| n.checked_add(512));
    let reservation = match layout {
        Some(layout) => charge.reserve_temp(layout).map(|()| layout),
        None => Err(ChargeFault::UnrepresentableCharge(
            Dimension::TemporaryBytes,
        )),
    };
    let result = match reservation {
        Ok(_) => (|| {
            let present = presence(charge, &view)?;
            version(charge, &view, &present)?;
            roles(charge, &present)?;
            intersection(charge, &present)?;
            Ok(())
        })(),
        Err(fault) => Err(CheckError::from(fault)),
    };
    let release = reservation
        .ok()
        .map(|reserved| charge.release_temp(reserved));
    let result = match release {
        Some(Err(fault)) => Err(CheckError::from(fault)),
        _ => result,
    };
    let outcome = match result {
        Ok(()) => StoredOutcome::Checked(ValidatedRequestIntent::new(view.borrowed())),
        Err(CheckError::Refused(reason)) => StoredOutcome::Refused(reason),
        Err(CheckError::Need(reason)) => StoredOutcome::Need(reason),
    };
    RequestIntakeAnswer::new(view, outcome, charge.usage())
}

pub fn check_issuance_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedIssuanceView<'a, N>,
    charge: &mut ConstructionCharge,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Issuance(view), charge)
}

pub fn check_movement_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedMovementView<'a, N>,
    charge: &mut ConstructionCharge,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Movement(view), charge)
}

pub fn check_declaration_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedDeclarationView<'a, N>,
    charge: &mut ConstructionCharge,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Declaration(view), charge)
}

#[cfg(test)]
mod tests;
