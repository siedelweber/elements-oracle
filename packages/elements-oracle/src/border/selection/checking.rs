//! Presence, support and agreement in one ordered path (´rule:sccheck:order´).

use super::values::*;

fn missing(location: SelectionLocation, role: SelectionRole) -> SelectionOutcome {
    SelectionOutcome::Need(SelectionNeed::Missing(location, role))
}

fn conflict(location: SelectionLocation, role: SelectionRole) -> SelectionOutcome {
    SelectionOutcome::Refused(SelectionRefused::ConflictingSubject(location, role))
}

fn missing_selection<N: SelectionNativeTypes>(
    values: &SelectionValues<'_, N>,
) -> Option<SelectionRole> {
    if values.genesis.is_none() {
        return Some(SelectionRole::Genesis);
    }
    if values.marker.is_none() {
        return Some(SelectionRole::Marker);
    }
    if values.burn.is_none() {
        return Some(SelectionRole::Burn);
    }
    if values.configuration.is_none() {
        return Some(SelectionRole::Configuration);
    }
    if values.interpretation.is_none() {
        return Some(SelectionRole::Interpretation);
    }
    if values.constants.is_none() {
        return Some(SelectionRole::Constants);
    }
    if values.premises.is_none() {
        return Some(SelectionRole::Premises);
    }
    if values.reading_profile.is_none() {
        return Some(SelectionRole::ReadingProfile);
    }
    if values.record_recipe.is_none() {
        return Some(SelectionRole::RecordRecipe);
    }
    if values.naming_recipe.is_none() {
        return Some(SelectionRole::NamingRecipe);
    }
    None
}

fn missing_claim<N: SelectionNativeTypes>(values: &ClaimValues<'_, N>) -> Option<SelectionRole> {
    if values.genesis.is_none() {
        return Some(SelectionRole::Genesis);
    }
    if values.marker.is_none() {
        return Some(SelectionRole::Marker);
    }
    if values.burn.is_none() {
        return Some(SelectionRole::Burn);
    }
    if values.configuration.is_none() {
        return Some(SelectionRole::Configuration);
    }
    if values.interpretation.is_none() {
        return Some(SelectionRole::Interpretation);
    }
    if values.constants.is_none() {
        return Some(SelectionRole::Constants);
    }
    if values.premises.is_none() {
        return Some(SelectionRole::Premises);
    }
    if values.reading_profile.is_none() {
        return Some(SelectionRole::ReadingProfile);
    }
    None
}

fn same_option<T>(left: Option<&T>, right: Option<&T>, equal: fn(&T, &T) -> bool) -> bool {
    match (left, right) {
        (Some(a), Some(b)) => equal(a, b),
        _ => false,
    }
}

fn same_marker<N: SelectionNativeTypes>(
    left: Option<&MarkerSelection<'_, N>>,
    right: Option<&MarkerSelection<'_, N>>,
) -> bool {
    match (left, right) {
        (Some(MarkerSelection::Selected(a)), Some(MarkerSelection::Selected(b))) => a == b,
        (Some(MarkerSelection::PendingOrigin(a)), Some(MarkerSelection::PendingOrigin(b))) => {
            N::same_pending_origin(a, b)
        }
        _ => false,
    }
}

fn claim_variant_matches<N: SelectionNativeTypes>(
    claim: &SelectionClaim<'_, N>,
    marker: Option<&MarkerSelection<'_, N>>,
) -> bool {
    matches!(
        (claim, marker),
        (
            SelectionClaim::Complete(_),
            Some(MarkerSelection::Selected(_))
        ) | (
            SelectionClaim::PendingOrigin,
            Some(MarkerSelection::PendingOrigin(_))
        )
    )
}

fn scope_variant_matches<N: SelectionNativeTypes>(scope: &ScopeAssociation<'_, N>) -> bool {
    matches!(
        (scope, scope.values().marker.as_ref()),
        (
            ScopeAssociation::Complete { .. },
            Some(MarkerSelection::Selected(_))
        ) | (
            ScopeAssociation::PendingOrigin { .. },
            Some(MarkerSelection::PendingOrigin(_))
        )
    )
}

fn claim_difference<N: SelectionNativeTypes>(
    intent: &SelectionValues<'_, N>,
    claim: &ClaimValues<'_, N>,
) -> Option<SelectionRole> {
    if intent.genesis != claim.genesis {
        return Some(SelectionRole::Genesis);
    }
    if !same_marker(intent.marker.as_ref(), claim.marker.as_ref()) {
        return Some(SelectionRole::Marker);
    }
    if intent.burn != claim.burn {
        return Some(SelectionRole::Burn);
    }
    if !same_option(
        intent.configuration,
        claim.configuration,
        N::same_configuration,
    ) {
        return Some(SelectionRole::Configuration);
    }
    if !same_option(
        intent.interpretation,
        claim.interpretation,
        N::same_interpretation,
    ) {
        return Some(SelectionRole::Interpretation);
    }
    if !same_option(intent.constants, claim.constants, N::same_constants) {
        return Some(SelectionRole::Constants);
    }
    if !same_option(intent.premises, claim.premises, N::same_premise_claims) {
        return Some(SelectionRole::Premises);
    }
    if !same_option(
        intent.reading_profile,
        claim.reading_profile,
        N::same_reading_profile,
    ) {
        return Some(SelectionRole::ReadingProfile);
    }
    None
}

fn selection_difference<N: SelectionNativeTypes>(
    left: &SelectionValues<'_, N>,
    right: &SelectionValues<'_, N>,
) -> Option<SelectionRole> {
    if left.genesis != right.genesis {
        return Some(SelectionRole::Genesis);
    }
    if !same_marker(left.marker.as_ref(), right.marker.as_ref()) {
        return Some(SelectionRole::Marker);
    }
    if left.burn != right.burn {
        return Some(SelectionRole::Burn);
    }
    if !same_option(
        left.configuration,
        right.configuration,
        N::same_configuration,
    ) {
        return Some(SelectionRole::Configuration);
    }
    if !same_option(
        left.interpretation,
        right.interpretation,
        N::same_interpretation,
    ) {
        return Some(SelectionRole::Interpretation);
    }
    if !same_option(left.constants, right.constants, N::same_constants) {
        return Some(SelectionRole::Constants);
    }
    if !same_option(left.premises, right.premises, N::same_premise_claims) {
        return Some(SelectionRole::Premises);
    }
    if !same_option(
        left.reading_profile,
        right.reading_profile,
        N::same_reading_profile,
    ) {
        return Some(SelectionRole::ReadingProfile);
    }
    if !same_option(
        left.record_recipe,
        right.record_recipe,
        N::same_record_recipe,
    ) {
        return Some(SelectionRole::RecordRecipe);
    }
    if !same_option(
        left.naming_recipe,
        right.naming_recipe,
        N::same_naming_recipe,
    ) {
        return Some(SelectionRole::NamingRecipe);
    }
    None
}

fn evaluate<N: SelectionNativeTypes>(
    intent: &SelectionIntent<'_, N>,
    basis: &AvailableSelectionBasis<'_, N>,
) -> SelectionOutcome {
    // Complete every presence pass before an opaque equality or support check (´tab:sccheck:precedence´).
    if let Some(role) = missing_selection(intent.values) {
        return missing(SelectionLocation::Intent, role);
    }
    let Some(support) = basis.support else {
        return missing(SelectionLocation::Support, SelectionRole::Support);
    };
    let Some(support_interpretation) = support.interpretation else {
        return missing(SelectionLocation::Support, SelectionRole::Interpretation);
    };
    let Some(applicability) = basis.applicability else {
        return missing(
            SelectionLocation::Applicability,
            SelectionRole::Applicability,
        );
    };
    let Some(claim) = applicability.claim.as_ref() else {
        return missing(SelectionLocation::Applicability, SelectionRole::Claim);
    };
    if applicability.applicability.is_none() {
        return missing(
            SelectionLocation::Applicability,
            SelectionRole::Applicability,
        );
    }
    if applicability.premise_account.is_none() {
        return missing(
            SelectionLocation::Applicability,
            SelectionRole::PremiseAccount,
        );
    }
    if let Some(role) = missing_claim(applicability.values) {
        return missing(SelectionLocation::Applicability, role);
    }
    let Some(scope) = basis.scope else {
        return missing(SelectionLocation::Scope, SelectionRole::Scope);
    };
    if let Some(role) = missing_selection(scope.values()) {
        return missing(SelectionLocation::Scope, role);
    }
    let original = match &intent.change {
        SelectionChange::Initial => None,
        SelectionChange::Replacement { original: None } => {
            return missing(SelectionLocation::Original, SelectionRole::Original);
        }
        SelectionChange::Replacement {
            original: Some(original),
        } => {
            if let Some(role) = missing_selection(original.values()) {
                return missing(SelectionLocation::Original, role);
            }
            Some(*original)
        }
    };

    // The supplied support status precedes subject agreement (´rule:sccheck:order´).
    if let SelectionSupportStatus::Unsupported(role) = support.status {
        return SelectionOutcome::Need(SelectionNeed::Unsupported(role));
    }
    if !same_option(
        intent.values.interpretation,
        Some(support_interpretation),
        N::same_interpretation,
    ) {
        return conflict(SelectionLocation::Support, SelectionRole::Interpretation);
    }
    if !claim_variant_matches(claim, applicability.values.marker.as_ref()) {
        return conflict(SelectionLocation::Applicability, SelectionRole::Marker);
    }
    if let Some(role) = claim_difference(intent.values, applicability.values) {
        return conflict(SelectionLocation::Applicability, role);
    }
    if !scope_variant_matches(scope) {
        return conflict(SelectionLocation::Scope, SelectionRole::Marker);
    }
    if let Some(role) = selection_difference(intent.values, scope.values()) {
        return conflict(SelectionLocation::Scope, role);
    }
    if let Some(original) = original {
        if !scope_variant_matches(original) {
            return conflict(SelectionLocation::Original, SelectionRole::Marker);
        }
        if let (
            ScopeAssociation::Complete {
                scope: proposed,
                values: proposed_values,
            },
            ScopeAssociation::Complete {
                scope: previous,
                values: previous_values,
            },
        ) = (scope, original)
        {
            // Both complete meanings are compared before their scope identities (´alg:sccheck:replacement´).
            let meaning_equal = selection_difference(proposed_values, previous_values).is_none();
            let scope_equal = N::same_scope(proposed, previous);
            if scope_equal && !meaning_equal {
                return SelectionOutcome::Refused(SelectionRefused::RebindingScope);
            }
            if meaning_equal && !scope_equal {
                return conflict(SelectionLocation::Scope, SelectionRole::Scope);
            }
        }
    }
    if matches!(scope, ScopeAssociation::PendingOrigin { .. }) {
        SelectionOutcome::PendingOrigin
    } else {
        SelectionOutcome::SelectionConsistent
    }
}

/// Compares a supplied selection with borrowed support and associations (´sig:scvalues:call´).
pub fn check_selection<'r, 'a: 'r, N: SelectionNativeTypes>(
    intent: &'r SelectionIntent<'a, N>,
    basis: &'r AvailableSelectionBasis<'a, N>,
) -> SelectionCheck<'r, 'a, N> {
    SelectionCheck {
        intent,
        basis,
        outcome: evaluate(intent, basis),
    }
}

#[cfg(test)]
mod tests;
