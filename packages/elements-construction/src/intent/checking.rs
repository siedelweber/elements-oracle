//! Ordered checks of supplied request fields (´alg:richeck:intake´).

use elements_witness_types::OutputSubject;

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

type Checked<T> = Result<T, CheckError>;

fn require<T>(value: Option<T>, field: Field) -> Checked<T> {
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
    funding: Option<&'a FundingView<'a, N>>,
) -> Checked<&'a FundingView<'a, N>> {
    let funding = require(funding, Field::Funding)?;
    require(funding.association, Field::Funding)?;
    require(funding.inputs, Field::FundingInputs)?;
    require(funding.fee_asset, Field::FeeAsset)?;
    require(funding.maximum_fee, Field::MaximumFee)?;
    let change = require(funding.change, Field::Change)?;
    for (index, row) in change.iter().enumerate() {
        require(row.asset, Field::ChangeAsset(index))?;
        require(row.destination, Field::ChangeDestination(index))?;
    }
    Ok(funding)
}

fn common_presence<'a, N: ConstructionNativeTypes>(
    common: &'a CommonIntentView<'a, N>,
    primary: Option<OutputSubject>,
    primary_field: Field,
    primary_role: Role,
    rest: impl FnOnce() -> Checked<()>,
) -> Checked<Present<'a, N>> {
    require(common.context, Field::Context)?;
    let primary = require(primary, primary_field)?;
    require(common.destination, Field::Destination)?;
    rest()?;
    let funding = funding_presence(common.funding)?;
    let placement = require(common.placement.as_ref(), Field::Placement)?;
    let intersection = match placement {
        PlacementView::OutsideLineage => None,
        PlacementView::Intersection(value) => Some(require(*value, Field::Intersection)?),
    };
    Ok(Present {
        primary,
        primary_role,
        funding,
        declaration: common.declaration,
        intersection,
    })
}

fn presence<'a, N: ConstructionNativeTypes>(view: &RequestView<'a, N>) -> Checked<Present<'a, N>> {
    match view {
        RequestView::Issuance(view) => common_presence(
            &view.common,
            view.issuing,
            Field::Issuing,
            Role::Issuing,
            || {
                require(view.contract_field, Field::ContractField)?;
                Ok(())
            },
        ),
        RequestView::Movement(view) => {
            common_presence(&view.common, view.unit, Field::Unit, Role::Unit, || {
                require(view.asset, Field::Asset)?;
                require(view.issuance, Field::Issuance)?;
                Ok(())
            })
        }
        RequestView::Declaration(view) => {
            require(view.context, Field::Context)?;
            let (primary, primary_role) = match &view.placement {
                DeclarationPlacementView::AtIssuance {
                    intent,
                    issuing,
                    contract_field,
                    destination,
                } => {
                    let primary = require(*issuing, Field::Issuing)?;
                    require(*destination, Field::Destination)?;
                    require(*intent, Field::Issuance)?;
                    require(*contract_field, Field::ContractField)?;
                    (primary, Role::Issuing)
                }
                DeclarationPlacementView::OnPath {
                    asset,
                    issuance,
                    unit,
                    destination,
                } => {
                    let primary = require(*unit, Field::Unit)?;
                    require(*destination, Field::Destination)?;
                    require(*asset, Field::Asset)?;
                    require(*issuance, Field::Issuance)?;
                    (primary, Role::Unit)
                }
            };
            let funding = funding_presence(view.funding)?;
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
    view: &RequestView<'a, N>,
    present: &Present<'a, N>,
) -> Checked<()> {
    let selected_version = match view {
        RequestView::Declaration(view) => {
            require(view.word, Field::DeclarationWord)?;
            Some(require(view.version, Field::DeclarationVersion)?)
        }
        _ => match present.declaration {
            Some(declaration) => {
                require(declaration.word, Field::DeclarationWord)?;
                Some(require(declaration.version, Field::DeclarationVersion)?)
            }
            None => None,
        },
    };
    if let Some(version) = selected_version {
        for component in [version.major, version.minor, version.patch] {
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

fn compare(previous: Occurrence, current: Occurrence) -> Checked<()> {
    if previous.subject == current.subject {
        Err(CheckError::Refused(
            RequestIntakeRefusal::ConflictingInputs(previous.role, current.role),
        ))
    } else {
        Ok(())
    }
}

fn compare_list(previous: &[OutputSubject], role: Role, current: Occurrence) -> Checked<()> {
    for (index, subject) in previous.iter().enumerate() {
        compare(
            Occurrence {
                subject: *subject,
                role: RoleOccurrence { role, index },
            },
            current,
        )?;
    }
    Ok(())
}

fn roles<'a, N: ConstructionNativeTypes>(present: &Present<'a, N>) -> Checked<()> {
    let primary = Occurrence {
        subject: present.primary,
        role: RoleOccurrence {
            role: present.primary_role,
            index: 0,
        },
    };
    let funding =
        present
            .funding
            .inputs
            .ok_or(CheckError::Need(RequestIntakeNeed::MissingOperand(
                Field::FundingInputs,
            )))?;
    for (index, subject) in funding.iter().enumerate() {
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Funding,
                index,
            },
        };
        compare(primary, current)?;
        compare_list(&funding[..index], Role::Funding, current)?;
    }
    let Some(intersection) = present.intersection else {
        return Ok(());
    };
    let handles = require(intersection.handles, Field::HandleInputs)?;
    for (index, subject) in handles.iter().enumerate() {
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Handle,
                index,
            },
        };
        compare(primary, current)?;
        compare_list(funding, Role::Funding, current)?;
        compare_list(&handles[..index], Role::Handle, current)?;
    }
    let sources = require(intersection.sources, Field::SourceInputs)?;
    for (index, subject) in sources.iter().enumerate() {
        let current = Occurrence {
            subject: *subject,
            role: RoleOccurrence {
                role: Role::Source,
                index,
            },
        };
        compare(primary, current)?;
        compare_list(funding, Role::Funding, current)?;
        compare_list(handles, Role::Handle, current)?;
        compare_list(&sources[..index], Role::Source, current)?;
    }
    Ok(())
}

fn changes<'a, N: ConstructionNativeTypes>(
    rows: Option<&'a [ChangeView<'a, N>]>,
) -> Checked<&'a [ChangeView<'a, N>]> {
    require(rows, Field::Surplus)
}

fn intersection<'a, N: ConstructionNativeTypes>(present: &Present<'a, N>) -> Checked<()> {
    let Some(intersection) = present.intersection else {
        return Ok(());
    };
    require(intersection.intent, Field::LineageIntent)?;
    require(intersection.constants, Field::LineageConstants)?;
    let selected = require(intersection.selected_asset, Field::SelectedAsset)?;
    let requested = require(intersection.requested_asset, Field::RequestedAsset)?;
    let fixed = require(intersection.fixed_deposit, Field::FixedDeposit)?;
    let requested_deposit = require(intersection.requested_deposit, Field::RequestedDeposit)?;
    let surplus = changes(intersection.surplus)?;
    for (index, row) in surplus.iter().enumerate() {
        require(row.asset, Field::SurplusAsset(index))?;
        require(row.destination, Field::SurplusDestination(index))?;
    }
    if !asset_eq(selected, requested) {
        return Err(fail(Field::RequestedAsset));
    }
    if !is_positive(fixed) {
        return Err(fail(Field::FixedDeposit));
    }
    if !amount_eq(fixed, requested_deposit) {
        return Err(fail(Field::RequestedDeposit));
    }
    Ok(())
}

fn check<'a, N: ConstructionNativeTypes>(view: RequestView<'a, N>) -> RequestIntakeAnswer<'a, N> {
    let result = (|| {
        let present = presence(&view)?;
        version(&view, &present)?;
        roles(&present)?;
        intersection(&present)?;
        Ok(())
    })();
    let outcome = match result {
        Ok(()) => StoredOutcome::Checked(ValidatedRequestIntent::new(view.borrowed())),
        Err(CheckError::Refused(reason)) => StoredOutcome::Refused(reason),
        Err(CheckError::Need(reason)) => StoredOutcome::Need(reason),
    };
    RequestIntakeAnswer::new(view, outcome)
}

pub fn check_issuance_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedIssuanceView<'a, N>,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Issuance(view))
}

pub fn check_movement_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedMovementView<'a, N>,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Movement(view))
}

pub fn check_declaration_intent<'a, N: ConstructionNativeTypes>(
    view: &'a SuppliedDeclarationView<'a, N>,
) -> RequestIntakeAnswer<'a, N> {
    check(RequestView::Declaration(view))
}

#[cfg(test)]
mod tests;
