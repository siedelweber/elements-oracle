//! Supplied-field local qualification (´def:wguide:scope´) (´rule:wpred:promotion´).

use core::mem::size_of;
use core::ptr;

#[cfg(test)]
use elements_witness_types::BlockHash;
use elements_witness_types::{
    AssetField, InputKind, IssuanceFields, NativeAsset, OutputFields, OutputSubject, Sign,
    TransactionId, ValueField,
};

use crate::border::{Dimension, LocalBudget, LocalCeilings, LocalUsage, MeterFault};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Family {
    Burn,
    Key,
    Marker,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FamilyFields {
    pub family: Family,
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub value: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FamilyObservation {
    NotFamily,
    FamilyFields(FamilyFields),
}

#[derive(Clone, Copy, Debug)]
pub enum Query<'a> {
    VisibleUnit { asset: NativeAsset },
    IssuanceEligibility,
    Burn { asset: NativeAsset },
    Declaration,
    FamilyVersion,
    MarkerCandidates { scripts: Option<&'a [&'a [u8]]> },
}

#[derive(Clone, Copy, Debug)]
pub struct LocalRequest<'a, B> {
    pub basis: &'a B,
    pub transaction: TransactionId,
    pub output_subject: Option<OutputSubject>,
    pub output_fields: Option<OutputFields<'a>>,
    pub issuance_fields: Option<IssuanceFields<'a>>,
    pub family_observation: Option<FamilyObservation>,
    pub query: Query<'a>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct AssumedFixtureBasis<'a> {
    branch: BlockHash,
    claims: &'a [&'a str],
}

#[cfg(test)]
impl<'a> AssumedFixtureBasis<'a> {
    pub const fn assume(branch: BlockHash, claims: &'a [&'a str]) -> Self {
        Self { branch, claims }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MissingOperand {
    OutputSubject,
    OutputFields,
    IssuanceFields,
    FamilyObservation,
    OutputScripts,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unable {
    MissingOperand(MissingOperand),
    ExhaustedDimension(Dimension),
    UnrepresentableCharge(Dimension),
}

impl From<MeterFault> for Unable {
    fn from(value: MeterFault) -> Self {
        match value {
            MeterFault::Exhausted(dimension) => Self::ExhaustedDimension(dimension),
            MeterFault::Unrepresentable(dimension) => Self::UnrepresentableCharge(dimension),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refused {
    ConflictingSubject,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BurnContribution<'a> {
    subject: OutputSubject,
    raw_asset: NativeAsset,
    magnitude: &'a [u8],
}

impl<'a> BurnContribution<'a> {
    pub const fn subject(&self) -> OutputSubject {
        self.subject
    }

    pub const fn raw_asset(&self) -> NativeAsset {
        self.raw_asset
    }

    pub const fn magnitude(&self) -> &'a [u8] {
        self.magnitude
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BurnResult<'a> {
    NoContribution,
    Contribution(BurnContribution<'a>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclarationResult {
    NoDeclaration,
    Word([u8; 32]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CandidateCount {
    pub count: u64,
    pub sole_index: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalValue<'a> {
    Bool(bool),
    Burn(BurnResult<'a>),
    Declaration(DeclarationResult),
    Candidates(CandidateCount),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalOutcome<'a> {
    Known(LocalValue<'a>),
    Unable(Unable),
    Refused(Refused),
}

#[derive(Clone, Copy, Debug)]
pub struct LocalAnswer<'r, 'a, B> {
    basis: &'a B,
    transaction: &'r TransactionId,
    output_subject: Option<&'r OutputSubject>,
    outcome: LocalOutcome<'a>,
    usage: LocalUsage,
}

impl<'r, 'a, B> LocalAnswer<'r, 'a, B> {
    pub const fn basis(&self) -> &'a B {
        self.basis
    }

    pub const fn transaction(&self) -> &'r TransactionId {
        self.transaction
    }

    pub const fn output_subject(&self) -> Option<&'r OutputSubject> {
        self.output_subject
    }

    pub const fn outcome(&self) -> LocalOutcome<'a> {
        self.outcome
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }
}

fn same_subject<B>(answer: &LocalAnswer<'_, '_, B>, request: &LocalRequest<'_, B>) -> bool {
    ptr::eq(answer.basis, request.basis)
        && ptr::eq(answer.transaction, &request.transaction)
        && match (answer.output_subject, request.output_subject.as_ref()) {
            (None, None) => true,
            (Some(actual), Some(expected)) => ptr::eq(actual, expected),
            _ => false,
        }
}

fn make_answer<'r, 'a, B>(
    request: &'r LocalRequest<'a, B>,
    basis: &'a B,
    transaction: &'r TransactionId,
    output_subject: Option<&'r OutputSubject>,
    outcome: LocalOutcome<'a>,
    usage: LocalUsage,
) -> LocalAnswer<'r, 'a, B> {
    let answer = LocalAnswer {
        basis,
        transaction,
        output_subject,
        outcome,
        usage,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_subject(&answer, request));
    answer
}

fn checked_add(total: usize, amount: usize) -> Result<usize, Unable> {
    total
        .checked_add(amount)
        .ok_or(Unable::UnrepresentableCharge(Dimension::InputBytes))
}

fn value_bytes(value: ValueField<'_>) -> Result<usize, Unable> {
    match value {
        ValueField::Explicit { magnitude, .. } => checked_add(2, magnitude.len()),
        ValueField::Confidential | ValueField::Null => Ok(1),
    }
}

fn supplied_bytes<B>(request: &LocalRequest<'_, B>) -> Result<usize, Unable> {
    let mut total = 32usize;
    total = checked_add(total, 1)?; // Query discriminant (´conv:winputs:usage´).
    if request.output_subject.is_some() {
        total = checked_add(total, 40)?;
    }
    if let Some(fields) = request.output_fields {
        total = checked_add(total, fields.script.len())?;
        total = checked_add(
            total,
            if matches!(fields.asset, AssetField::Explicit(_)) {
                33
            } else {
                1
            },
        )?;
        total = checked_add(total, value_bytes(fields.value)?)?;
    }
    if let Some(issuance) = request.issuance_fields {
        total = checked_add(total, 35)?; // Kind, two flags, and nonce.
        total = checked_add(total, value_bytes(issuance.amount)?)?;
        total = checked_add(total, value_bytes(issuance.reissuance_token)?)?;
    }
    if let Some(observation) = request.family_observation {
        total = checked_add(
            total,
            match observation {
                FamilyObservation::NotFamily => 1,
                FamilyObservation::FamilyFields(_) => 58,
            },
        )?;
    }
    match request.query {
        Query::VisibleUnit { .. } | Query::Burn { .. } => total = checked_add(total, 32)?,
        Query::MarkerCandidates {
            scripts: Some(scripts),
        } => {
            for script in scripts {
                total = checked_add(total, script.len())?;
            }
        }
        _ => {}
    }
    Ok(total)
}

// Copies of these concrete value layouts, the budget, a reversed asset, and
// fixed scan locals fit below this sum plus its 256-byte call-frame margin
// (´alg:winputs:charge´). B is held by reference and is never copied.
fn stack_bound<B>() -> Result<usize, MeterFault> {
    let sizes = [
        size_of::<LocalRequest<'_, B>>(),
        size_of::<LocalAnswer<'_, '_, B>>(),
        size_of::<LocalBudget>(),
        size_of::<OutputFields<'_>>(),
        size_of::<IssuanceFields<'_>>(),
        size_of::<FamilyObservation>(),
        size_of::<BurnContribution<'_>>(),
        size_of::<CandidateCount>(),
        size_of::<[u8; 32]>(),
        256,
    ];
    sizes.into_iter().try_fold(0usize, |n, size| {
        n.checked_add(size)
            .ok_or(MeterFault::Unrepresentable(Dimension::TemporaryBytes))
    })
}

pub fn qualify<'r, 'a, B>(
    request: &'r LocalRequest<'a, B>,
    ceilings: LocalCeilings,
) -> LocalAnswer<'r, 'a, B> {
    qualify_with_budget(request, LocalBudget::new(ceilings))
}

pub(crate) fn qualify_with_budget<'r, 'a, B>(
    request: &'r LocalRequest<'a, B>,
    mut budget: LocalBudget,
) -> LocalAnswer<'r, 'a, B> {
    let outcome = qualify_inner(request, &mut budget);
    make_answer(
        request,
        request.basis,
        &request.transaction,
        request.output_subject.as_ref(),
        outcome,
        budget.usage(),
    )
}

fn qualify_inner<'a, B>(
    request: &LocalRequest<'a, B>,
    budget: &mut LocalBudget,
) -> LocalOutcome<'a> {
    let mut run = || -> Result<LocalValue<'a>, LocalOutcome<'a>> {
        if let Query::MarkerCandidates {
            scripts: Some(scripts),
        } = request.query
        {
            budget
                .reserve_work(scripts.len())
                .map_err(|fault| LocalOutcome::Unable(fault.into()))?;
        }
        let input = supplied_bytes(request).map_err(LocalOutcome::Unable)?;
        budget
            .input(input)
            .map_err(|fault| LocalOutcome::Unable(fault.into()))?;
        let bound = stack_bound::<B>().map_err(|fault| LocalOutcome::Unable(fault.into()))?;
        budget
            .reserve_temp(bound)
            .map_err(|fault| LocalOutcome::Unable(fault.into()))?;
        let result = calculate(request, budget);
        budget.release_temp(bound);
        result
    };
    match run() {
        Ok(value) => LocalOutcome::Known(value),
        Err(outcome) => outcome,
    }
}

fn require<T: Copy>(slot: Option<T>, missing: MissingOperand) -> Result<T, LocalOutcome<'static>> {
    slot.ok_or(LocalOutcome::Unable(Unable::MissingOperand(missing)))
}

fn calculate<'a, B>(
    request: &LocalRequest<'a, B>,
    budget: &mut LocalBudget,
) -> Result<LocalValue<'a>, LocalOutcome<'a>> {
    budget
        .reserve_work(1)
        .map_err(|fault| LocalOutcome::Unable(fault.into()))?;
    if let Some(subject) = request.output_subject
        && !compare_role(
            subject.transaction.as_bytes(),
            request.transaction.as_bytes(),
            budget,
        )
        .map_err(|fault| LocalOutcome::Unable(fault.into()))?
    {
        return Err(LocalOutcome::Refused(Refused::ConflictingSubject));
    }
    let meter = |fault: MeterFault| LocalOutcome::Unable(fault.into());
    let value = match request.query {
        Query::VisibleUnit { asset } => {
            let _ = require(request.output_subject, MissingOperand::OutputSubject)?;
            let fields = require(request.output_fields, MissingOperand::OutputFields)?;
            LocalValue::Bool(visible_unit(fields, asset, budget).map_err(meter)?)
        }
        Query::IssuanceEligibility => {
            let issuance = require(request.issuance_fields, MissingOperand::IssuanceFields)?;
            LocalValue::Bool(issuance_eligible(issuance, budget).map_err(meter)?)
        }
        Query::Burn { asset } => {
            let subject = require(request.output_subject, MissingOperand::OutputSubject)?;
            let fields = require(request.output_fields, MissingOperand::OutputFields)?;
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Burn(burn(subject, fields, family, asset, budget).map_err(meter)?)
        }
        Query::Declaration => {
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Declaration(declaration(family, budget).map_err(meter)?)
        }
        Query::FamilyVersion => {
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Bool(accepted_version(family, budget).map_err(meter)?)
        }
        Query::MarkerCandidates { scripts } => {
            let scripts = require(scripts, MissingOperand::OutputScripts)?;
            LocalValue::Candidates(candidates(scripts, budget).map_err(meter)?)
        }
    };
    Ok(value)
}

fn significant<'a>(magnitude: &'a [u8], budget: &mut LocalBudget) -> Result<&'a [u8], MeterFault> {
    let reserved = magnitude.len();
    budget.reserve_work(reserved)?;
    let mut start = 0;
    while start < magnitude.len() && magnitude[start] == 0 {
        start += 1;
    }
    let inspected = start + usize::from(start < magnitude.len());
    budget.reconcile_work(reserved, inspected);
    Ok(&magnitude[start..])
}

fn is_one(value: ValueField<'_>, budget: &mut LocalBudget) -> Result<bool, MeterFault> {
    budget.reserve_work(1)?;
    let ValueField::Explicit { sign, magnitude } = value else {
        return Ok(false);
    };
    let significant = significant(magnitude, budget)?;
    if significant.len() != 1 || sign != Sign::Positive {
        return Ok(false);
    }
    budget.reserve_work(1)?;
    Ok(significant[0] == 1)
}

fn nonnegative_magnitude<'a>(
    value: ValueField<'a>,
    budget: &mut LocalBudget,
) -> Result<Option<&'a [u8]>, MeterFault> {
    budget.reserve_work(1)?;
    let ValueField::Explicit { sign, magnitude } = value else {
        return Ok(None);
    };
    let significant = significant(magnitude, budget)?;
    Ok((sign == Sign::Positive || significant.is_empty()).then_some(magnitude))
}

pub(crate) fn compare_role(
    actual: &[u8; 32],
    expected: &[u8; 32],
    budget: &mut LocalBudget,
) -> Result<bool, MeterFault> {
    budget.reserve_work(33)?;
    let mut inspected = 0;
    let mut same = true;
    for (a, b) in actual.iter().zip(expected) {
        inspected += 1;
        if a != b {
            same = false;
            break;
        }
    }
    budget.reconcile_work(33, inspected + 1);
    Ok(same)
}

fn equal_asset(
    actual: NativeAsset,
    expected: NativeAsset,
    budget: &mut LocalBudget,
) -> Result<bool, MeterFault> {
    compare_role(actual.as_bytes(), expected.as_bytes(), budget)
}

pub(crate) fn visible_unit(
    fields: OutputFields<'_>,
    asset: NativeAsset,
    budget: &mut LocalBudget,
) -> Result<bool, MeterFault> {
    budget.reserve_work(1)?;
    let AssetField::Explicit(actual) = fields.asset else {
        return Ok(false);
    };
    Ok(equal_asset(actual, asset, budget)? && is_one(fields.value, budget)?)
}

pub(crate) fn issuance_eligible(
    fields: IssuanceFields<'_>,
    budget: &mut LocalBudget,
) -> Result<bool, MeterFault> {
    budget.reserve_work(3)?;
    let ordinary = fields.input_kind == InputKind::Ordinary;
    let on_branch = fields.producer_on_branch;
    let present = fields.issuance_present;
    if !ordinary || !on_branch || !present {
        return Ok(false);
    }
    budget.reserve_work(32)?;
    let mut inspected = 0;
    let mut zero_nonce = true;
    for byte in fields.blinding_nonce {
        inspected += 1;
        if byte != 0 {
            zero_nonce = false;
            break;
        }
    }
    budget.reconcile_work(32, inspected);
    if !zero_nonce || !is_one(fields.amount, budget)? {
        return Ok(false);
    }
    budget.reserve_work(1)?;
    Ok(fields.reissuance_token == ValueField::Null)
}

pub(crate) fn accepted_version(
    observation: FamilyObservation,
    budget: &mut LocalBudget,
) -> Result<bool, MeterFault> {
    budget.reserve_work(1)?;
    let FamilyObservation::FamilyFields(fields) = observation else {
        return Ok(false);
    };
    let inspected = match fields.family {
        Family::Burn | Family::Key => 17,
        Family::Marker => 25,
    };
    budget.reserve_work(inspected)?;
    let major = fields.major == 0;
    let minor = fields.minor == 0;
    Ok(match fields.family {
        Family::Burn | Family::Key => major && minor,
        Family::Marker => {
            let patch = fields.patch == 0;
            major && minor && patch
        }
    })
}

fn burn_matches(
    contribution: &BurnContribution<'_>,
    subject: OutputSubject,
    magnitude: &[u8],
    payload: &[u8; 32],
) -> bool {
    contribution.subject == subject
        && ptr::eq(contribution.magnitude.as_ptr(), magnitude.as_ptr())
        && contribution.magnitude.len() == magnitude.len()
        && contribution
            .raw_asset
            .as_bytes()
            .iter()
            .zip(payload.iter().rev())
            .all(|(a, b)| a == b)
}

fn make_burn<'a>(
    subject: OutputSubject,
    magnitude: &'a [u8],
    payload: &[u8; 32],
    raw_asset: NativeAsset,
) -> BurnContribution<'a> {
    let contribution = BurnContribution {
        subject,
        raw_asset,
        magnitude,
    };
    // (´inv:composition:exact-amounts´)
    debug_assert!(burn_matches(&contribution, subject, magnitude, payload));
    contribution
}

pub(crate) fn burn<'a>(
    subject: OutputSubject,
    fields: OutputFields<'a>,
    observation: FamilyObservation,
    selected_asset: NativeAsset,
    budget: &mut LocalBudget,
) -> Result<BurnResult<'a>, MeterFault> {
    if !accepted_version(observation, budget)? {
        return Ok(BurnResult::NoContribution);
    }
    let FamilyObservation::FamilyFields(family) = observation else {
        return Ok(BurnResult::NoContribution);
    };
    budget.reserve_work(1)?;
    if family.family != Family::Burn {
        return Ok(BurnResult::NoContribution);
    }
    budget.reserve_work(1)?;
    let AssetField::Explicit(asset) = fields.asset else {
        return Ok(BurnResult::NoContribution);
    };
    if !equal_asset(asset, selected_asset, budget)? {
        return Ok(BurnResult::NoContribution);
    }
    let Some(magnitude) = nonnegative_magnitude(fields.value, budget)? else {
        return Ok(BurnResult::NoContribution);
    };
    budget.reserve_work(32)?;
    let raw_asset = NativeAsset::from_bytes(core::array::from_fn(|i| family.value[31 - i]));
    Ok(BurnResult::Contribution(make_burn(
        subject,
        magnitude,
        &family.value,
        raw_asset,
    )))
}

pub(crate) fn declaration(
    observation: FamilyObservation,
    budget: &mut LocalBudget,
) -> Result<DeclarationResult, MeterFault> {
    if !accepted_version(observation, budget)? {
        return Ok(DeclarationResult::NoDeclaration);
    }
    let FamilyObservation::FamilyFields(family) = observation else {
        return Ok(DeclarationResult::NoDeclaration);
    };
    budget.reserve_work(1)?;
    if family.family != Family::Key {
        return Ok(DeclarationResult::NoDeclaration);
    }
    budget.reserve_work(32)?;
    Ok(DeclarationResult::Word(family.value))
}

const MARKER_PREFIX: [u8; 11] = [
    0xa3, 0x00, 0x68, 0x6f, 0x2e, 0x70, 0x6e, 0x2e, 0x74, 0x2e, 0x6d,
];

fn raw_candidate(script: &[u8]) -> (bool, usize) {
    let mut inspected = 0usize;
    let mut byte = |index: usize| {
        let value = script.get(index).copied();
        inspected += usize::from(value.is_some());
        value
    };
    if byte(0) != Some(0x6a) {
        return (false, inspected);
    }
    let Some(opcode) = byte(1) else {
        return (false, inspected);
    };
    let (header, length) = match opcode {
        0x00..=0x4b => (2usize, u32::from(opcode)),
        0x4c => {
            let Some(length) = byte(2) else {
                return (false, inspected);
            };
            (3, u32::from(length))
        }
        0x4d => {
            let (Some(a), Some(b)) = (byte(2), byte(3)) else {
                return (false, inspected);
            };
            (4, u32::from(u16::from_le_bytes([a, b])))
        }
        0x4e => {
            let (Some(a), Some(b), Some(c), Some(d)) = (byte(2), byte(3), byte(4), byte(5)) else {
                return (false, inspected);
            };
            (6, u32::from_le_bytes([a, b, c, d]))
        }
        _ => return (false, inspected),
    };
    if length < 11 || script.len().saturating_sub(header) < 11 {
        return (false, inspected);
    }
    for (index, expected) in MARKER_PREFIX.iter().enumerate() {
        if byte(header + index) != Some(*expected) {
            return (false, inspected);
        }
    }
    (true, inspected)
}

pub(crate) fn candidate(script: &[u8], budget: &mut LocalBudget) -> Result<bool, MeterFault> {
    let reserved = script.len().min(17);
    budget.reserve_work(reserved)?;
    let (found, inspected) = raw_candidate(script);
    budget.reconcile_work(reserved, inspected);
    Ok(found)
}

pub(crate) fn candidates(
    scripts: &[&[u8]],
    budget: &mut LocalBudget,
) -> Result<CandidateCount, MeterFault> {
    let mut count = 0u64;
    let mut sole_index = None;
    for (index, script) in scripts.iter().enumerate() {
        budget.reserve_work(1)?;
        if candidate(script, budget)? {
            let index = u64::try_from(index)
                .map_err(|_| MeterFault::Unrepresentable(Dimension::WorkUnits))?;
            count = count
                .checked_add(1)
                .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))?;
            sole_index = (count == 1).then_some(index);
        }
    }
    Ok(CandidateCount { count, sole_index })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ceilings() -> LocalCeilings {
        LocalCeilings {
            input_bytes: u64::MAX,
            work_units: u64::MAX,
            temporary_bytes: u64::MAX,
            resident_bytes: u64::MAX,
            output_bytes: u64::MAX,
        }
    }

    fn budget() -> LocalBudget {
        LocalBudget::new(ceilings())
    }

    fn family(
        family: Family,
        major: u64,
        minor: u64,
        patch: u64,
        value: [u8; 32],
    ) -> FamilyObservation {
        FamilyObservation::FamilyFields(FamilyFields {
            family,
            major,
            minor,
            patch,
            value,
        })
    }

    /// ´test:unit:fields-distinguish-values´
    #[test]
    fn fields_distinguish_values() {
        // (´verif:wpred:fields´)
        let one = [1];
        let two = [2];
        let zero = [0];
        let wide = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        let asset = NativeAsset::from_bytes([3; 32]);
        let wrong_asset = NativeAsset::from_bytes([4; 32]);
        let value_one = ValueField::Explicit {
            sign: Sign::Positive,
            magnitude: &one,
        };
        let eligible = IssuanceFields::new(
            InputKind::Ordinary,
            true,
            true,
            [0; 32],
            value_one,
            ValueField::Null,
        );
        assert_eq!(issuance_eligible(eligible, &mut budget()), Ok(true));
        let variants = [
            IssuanceFields {
                input_kind: InputKind::PegIn,
                ..eligible
            },
            IssuanceFields {
                input_kind: InputKind::Coinbase,
                ..eligible
            },
            IssuanceFields {
                producer_on_branch: false,
                ..eligible
            },
            IssuanceFields {
                issuance_present: false,
                ..eligible
            },
            IssuanceFields {
                blinding_nonce: [1; 32],
                ..eligible
            },
            IssuanceFields {
                amount: ValueField::Confidential,
                ..eligible
            },
            IssuanceFields {
                amount: ValueField::Explicit {
                    sign: Sign::Positive,
                    magnitude: &two,
                },
                ..eligible
            },
            IssuanceFields {
                reissuance_token: value_one,
                ..eligible
            },
        ];
        for variant in variants {
            assert_eq!(issuance_eligible(variant, &mut budget()), Ok(false));
        }

        let unspendable = OutputFields::new(&[0x6a], AssetField::Explicit(asset), value_one);
        assert_eq!(visible_unit(unspendable, asset, &mut budget()), Ok(true));
        assert_eq!(
            visible_unit(unspendable, wrong_asset, &mut budget()),
            Ok(false)
        );
        let hidden = OutputFields {
            value: ValueField::Confidential,
            ..unspendable
        };
        assert_eq!(visible_unit(hidden, asset, &mut budget()), Ok(false));
        let padded = OutputFields {
            value: ValueField::Explicit {
                sign: Sign::Positive,
                magnitude: &[0, 0, 1],
            },
            ..unspendable
        };
        assert_eq!(visible_unit(padded, asset, &mut budget()), Ok(true));

        let payload = core::array::from_fn(|i| i as u8);
        let observation = family(Family::Burn, 0, 0, u64::MAX, payload);
        let subject = OutputSubject::new(TransactionId::from_bytes([8; 32]), 7);
        let zero_fields = OutputFields {
            value: ValueField::Explicit {
                sign: Sign::Negative,
                magnitude: &zero,
            },
            ..unspendable
        };
        assert!(
            matches!(burn(subject, zero_fields, observation, asset, &mut budget()), Ok(BurnResult::Contribution(c)) if c.magnitude == zero)
        );
        let wide_fields = OutputFields {
            value: ValueField::Explicit {
                sign: Sign::Positive,
                magnitude: &wide,
            },
            ..unspendable
        };
        let result = burn(subject, wide_fields, observation, asset, &mut budget());
        assert!(
            matches!(result, Ok(BurnResult::Contribution(c)) if c.subject == subject && c.magnitude == wide && c.raw_asset.as_bytes()[0] == 31 && c.raw_asset.as_bytes()[31] == 0)
        );
        assert_eq!(
            burn(
                subject,
                wide_fields,
                observation,
                wrong_asset,
                &mut budget()
            ),
            Ok(BurnResult::NoContribution)
        );
        let key = family(Family::Key, 0, 0, u64::MAX, payload);
        assert_eq!(
            declaration(key, &mut budget()),
            Ok(DeclarationResult::Word(payload))
        );
        assert_eq!(
            declaration(observation, &mut budget()),
            Ok(DeclarationResult::NoDeclaration)
        );

        for kind in [Family::Burn, Family::Key] {
            assert_eq!(
                accepted_version(family(kind, 0, 0, 0, payload), &mut budget()),
                Ok(true)
            );
            assert_eq!(
                accepted_version(family(kind, 0, 0, u64::MAX, payload), &mut budget()),
                Ok(true)
            );
            assert_eq!(
                accepted_version(family(kind, 1, 0, 0, payload), &mut budget()),
                Ok(false)
            );
            assert_eq!(
                accepted_version(family(kind, 0, 1, 0, payload), &mut budget()),
                Ok(false)
            );
        }
        assert_eq!(
            accepted_version(family(Family::Marker, 0, 0, 0, payload), &mut budget()),
            Ok(true)
        );
        assert_eq!(
            accepted_version(family(Family::Marker, 0, 0, 1, payload), &mut budget()),
            Ok(false)
        );
    }

    /// ´test:unit:candidates-count-raw-prefixes´
    #[test]
    fn candidates_count_raw_prefixes() {
        // (´verif:wpred:candidates´)
        const CANONICAL_MARKER: [u8; 53] = [
            0x6a, 0x33, 0xa3, 0x00, 0x68, 0x6f, 0x2e, 0x70, 0x6e, 0x2e, 0x74, 0x2e, 0x6d, 0x01,
            0x83, 0x00, 0x00, 0x00, 0x02, 0x58, 0x20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let unfinished = [
            0x6a, 0x4c, 0x0b, 0xa3, 0x00, 0x68, 0x6f, 0x2e, 0x70, 0x6e, 0x2e, 0x74, 0x2e, 0x6d,
        ];
        assert_eq!(candidate(&CANONICAL_MARKER, &mut budget()), Ok(true));
        assert_eq!(candidate(&unfinished, &mut budget()), Ok(true));
        assert_eq!(
            candidates(&[&CANONICAL_MARKER, &unfinished], &mut budget()),
            Ok(CandidateCount {
                count: 2,
                sole_index: None
            })
        );
        let prefix = MARKER_PREFIX;
        let direct = [&[0x6a, 0x0b][..], &prefix].concat();
        let wide16 = [&[0x6a, 0x4d, 0x0b, 0x00][..], &prefix].concat();
        let wide32 = [&[0x6a, 0x4e, 0x0b, 0x00, 0x00, 0x00][..], &prefix].concat();
        let missing_remainder = [&[0x6a, 0x20][..], &prefix].concat();
        for script in [
            &direct[..],
            &unfinished[..],
            &wide16[..],
            &wide32[..],
            &missing_remainder[..],
        ] {
            assert_eq!(candidate(script, &mut budget()), Ok(true));
        }
        let non_push = [&[0x6a, 0x4f][..], &prefix].concat();
        let too_short16 = [&[0x6a, 0x4d, 0x0a, 0x00][..], &prefix].concat();
        let length_ten = [&[0x6a, 0x0a][..], &prefix].concat();
        let truncated = [&[0x6a, 0x0b][..], &prefix[..10]].concat();
        let mut changed = direct.clone();
        changed[12] ^= 1;
        for script in [
            &non_push[..],
            &[0x6a, 0x4c][..],
            &too_short16,
            &length_ten,
            &truncated,
            &changed,
        ] {
            assert_eq!(candidate(script, &mut budget()), Ok(false));
        }
        let mut tight = LocalBudget::new(LocalCeilings {
            work_units: 15,
            ..ceilings()
        });
        assert_eq!(
            candidates(&[&direct, &unfinished], &mut tight),
            Err(MeterFault::Exhausted(Dimension::WorkUnits))
        );
    }

    /// ´test:unit:boundary-retains-conditional-subject´
    #[test]
    fn boundary_retains_conditional_subject() {
        // (´verif:wpred:boundary´) (´verif:wpred:assertions´)
        let claims = ["branch", "output"];
        let first = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let second = AssumedFixtureBasis::assume(BlockHash::from_bytes([2; 32]), &claims);
        assert_ne!(first.branch, second.branch);
        assert_eq!(first.claims, &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let subject = OutputSubject::new(transaction, 4);
        let selected_asset = NativeAsset::from_bytes([5; 32]);
        let magnitude = [0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        let payload = core::array::from_fn(|i| i as u8);
        let fields = OutputFields::new(
            &[0x6a],
            AssetField::Explicit(selected_asset),
            ValueField::Explicit {
                sign: Sign::Positive,
                magnitude: &magnitude,
            },
        );
        let observation = family(Family::Burn, 0, 0, 0, payload);
        let request = LocalRequest {
            basis: &first,
            transaction,
            output_subject: Some(subject),
            output_fields: Some(fields),
            issuance_fields: None,
            family_observation: Some(observation),
            query: Query::Burn {
                asset: selected_asset,
            },
        };
        let generous = ceilings();
        let answer = qualify(&request, generous);
        assert!(ptr::eq(answer.basis, &first));
        assert!(ptr::eq(answer.transaction, &request.transaction));
        assert!(same_subject(&answer, &request));
        assert!(
            answer.usage.input_bytes > 0
                && answer.usage.work_units > 0
                && answer.usage.temporary_high_water > 0
        );
        assert_eq!(answer.usage.temporary_bytes, 0);
        assert!(
            matches!(answer.outcome, LocalOutcome::Known(LocalValue::Burn(BurnResult::Contribution(c))) if c.subject == subject && c.magnitude == magnitude && c.raw_asset.as_bytes()[0] == 31)
        );

        let missing = LocalRequest {
            family_observation: None,
            ..request
        };
        assert_eq!(
            qualify(&missing, generous).outcome,
            LocalOutcome::Unable(Unable::MissingOperand(MissingOperand::FamilyObservation))
        );
        let not_family = LocalRequest {
            family_observation: Some(FamilyObservation::NotFamily),
            ..request
        };
        assert_eq!(
            qualify(&not_family, generous).outcome,
            LocalOutcome::Known(LocalValue::Burn(BurnResult::NoContribution))
        );
        let other_branch = LocalRequest {
            basis: &second,
            ..request
        };
        let other_answer = qualify(&other_branch, generous);
        assert!(ptr::eq(other_answer.basis, &second));
        assert!(matches!(
            other_answer.outcome,
            LocalOutcome::Known(LocalValue::Burn(BurnResult::Contribution(_)))
        ));
        let conflict = LocalRequest {
            transaction: TransactionId::from_bytes([4; 32]),
            ..request
        };
        assert_eq!(
            qualify(&conflict, generous).outcome,
            LocalOutcome::Refused(Refused::ConflictingSubject)
        );

        let wrong_subject = OutputSubject::new(transaction, 5);
        let wrong = LocalRequest {
            output_subject: Some(wrong_subject),
            ..request
        };
        let constructed = LocalAnswer {
            basis: &first,
            transaction: &request.transaction,
            output_subject: wrong.output_subject.as_ref(),
            outcome: answer.outcome,
            usage: answer.usage,
        };
        assert!(!same_subject(&constructed, &request));
        #[cfg(debug_assertions)]
        {
            assert!(
                std::panic::catch_unwind(|| make_answer(
                    &request,
                    &first,
                    &request.transaction,
                    wrong.output_subject.as_ref(),
                    answer.outcome,
                    answer.usage
                ))
                .is_err()
            );
            let bad_asset = NativeAsset::from_bytes([0; 32]);
            let bad = BurnContribution {
                subject,
                raw_asset: bad_asset,
                magnitude: &magnitude,
            };
            assert!(!burn_matches(&bad, subject, &magnitude, &payload));
            assert!(
                std::panic::catch_unwind(|| make_burn(subject, &magnitude, &payload, bad_asset))
                    .is_err()
            );
        }
    }
}
