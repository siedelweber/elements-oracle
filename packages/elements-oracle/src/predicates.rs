//! Supplied-field local qualification (´def:wguide:scope´) (´rule:wpred:promotion´).

use core::ptr;

#[cfg(test)]
use elements_witness_types::BlockHash;
use elements_witness_types::{
    AssetField, BurnTarget, InputKind, IssuanceFields, NativeAsset, OutputFields, OutputSubject,
    Sign, TransactionId, ValueField,
};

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
    UnrepresentableCount,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refused {
    ConflictingSubject,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BurnContribution<'a> {
    subject: OutputSubject,
    target: BurnTarget,
    magnitude: &'a [u8],
}

impl<'a> BurnContribution<'a> {
    pub const fn subject(&self) -> OutputSubject {
        self.subject
    }
    pub const fn target(&self) -> BurnTarget {
        self.target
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
) -> LocalAnswer<'r, 'a, B> {
    let answer = LocalAnswer {
        basis,
        transaction,
        output_subject,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_subject(&answer, request));
    answer
}

pub fn qualify<'r, 'a, B>(request: &'r LocalRequest<'a, B>) -> LocalAnswer<'r, 'a, B> {
    // (´sig:winputs:answer´)
    let outcome = match calculate(request) {
        Ok(value) => LocalOutcome::Known(value),
        Err(outcome) => outcome,
    };
    make_answer(
        request,
        request.basis,
        &request.transaction,
        request.output_subject.as_ref(),
        outcome,
    )
}

fn require<T: Copy>(slot: Option<T>, missing: MissingOperand) -> Result<T, LocalOutcome<'static>> {
    slot.ok_or(LocalOutcome::Unable(Unable::MissingOperand(missing)))
}

fn calculate<'a, B>(request: &LocalRequest<'a, B>) -> Result<LocalValue<'a>, LocalOutcome<'a>> {
    // (´alg:winputs:charge´) Each required operand is read at its semantic point of use.
    if let Some(subject) = request.output_subject
        && !compare_role(
            subject.transaction.as_bytes(),
            request.transaction.as_bytes(),
        )
    {
        return Err(LocalOutcome::Refused(Refused::ConflictingSubject));
    }
    let value = match request.query {
        Query::VisibleUnit { asset } => {
            let _ = require(request.output_subject, MissingOperand::OutputSubject)?;
            let fields = require(request.output_fields, MissingOperand::OutputFields)?;
            LocalValue::Bool(visible_unit(fields, asset))
        }
        Query::IssuanceEligibility => {
            let issuance = require(request.issuance_fields, MissingOperand::IssuanceFields)?;
            LocalValue::Bool(issuance_eligible(issuance))
        }
        Query::Burn { asset } => {
            let subject = require(request.output_subject, MissingOperand::OutputSubject)?;
            let fields = require(request.output_fields, MissingOperand::OutputFields)?;
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Burn(burn(subject, fields, family, asset))
        }
        Query::Declaration => {
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Declaration(declaration(family))
        }
        Query::FamilyVersion => {
            let family = require(
                request.family_observation,
                MissingOperand::FamilyObservation,
            )?;
            LocalValue::Bool(accepted_version(family))
        }
        Query::MarkerCandidates { scripts } => {
            let scripts = require(scripts, MissingOperand::OutputScripts)?;
            LocalValue::Candidates(candidates(scripts).map_err(LocalOutcome::Unable)?)
        }
    };
    Ok(value)
}

fn significant(magnitude: &[u8]) -> &[u8] {
    let first = magnitude
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(magnitude.len());
    &magnitude[first..]
}

fn is_one(value: ValueField<'_>) -> bool {
    let ValueField::Explicit { sign, magnitude } = value else {
        return false;
    };
    significant(magnitude) == [1] && sign == Sign::Positive
}

fn nonnegative_magnitude(value: ValueField<'_>) -> Option<&[u8]> {
    let ValueField::Explicit { sign, magnitude } = value else {
        return None;
    };
    (sign == Sign::Positive || significant(magnitude).is_empty()).then_some(magnitude)
}

pub(crate) fn compare_role(actual: &[u8; 32], expected: &[u8; 32]) -> bool {
    actual == expected
}

fn equal_asset(actual: NativeAsset, expected: NativeAsset) -> bool {
    compare_role(actual.as_bytes(), expected.as_bytes())
}

pub(crate) fn visible_unit(fields: OutputFields<'_>, asset: NativeAsset) -> bool {
    let AssetField::Explicit(actual) = fields.asset else {
        return false;
    };
    equal_asset(actual, asset) && is_one(fields.value)
}

pub(crate) fn issuance_eligible(fields: IssuanceFields<'_>) -> bool {
    if fields.input_kind != InputKind::Ordinary
        || !fields.producer_on_branch
        || !fields.issuance_present
    {
        return false;
    }
    fields.blinding_nonce.iter().all(|byte| *byte == 0)
        && is_one(fields.amount)
        && fields.reissuance_token == ValueField::Null
}

pub(crate) fn accepted_version(observation: FamilyObservation) -> bool {
    let FamilyObservation::FamilyFields(fields) = observation else {
        return false;
    };
    fields.major == 0 && fields.minor == 0 && (fields.family != Family::Marker || fields.patch == 0)
}

fn burn_matches(
    contribution: &BurnContribution<'_>,
    subject: OutputSubject,
    magnitude: &[u8],
) -> bool {
    contribution.subject == subject
        && ptr::eq(contribution.magnitude.as_ptr(), magnitude.as_ptr())
        && contribution.magnitude.len() == magnitude.len()
}

fn make_burn<'a>(
    subject: OutputSubject,
    magnitude: &'a [u8],
    target: BurnTarget,
) -> BurnContribution<'a> {
    let contribution = BurnContribution {
        subject,
        target,
        magnitude,
    };
    // (´inv:composition:exact-amounts´)
    debug_assert!(burn_matches(&contribution, subject, magnitude));
    contribution
}

pub(crate) fn burn<'a>(
    subject: OutputSubject,
    fields: OutputFields<'a>,
    observation: FamilyObservation,
    selected_asset: NativeAsset,
) -> BurnResult<'a> {
    if !accepted_version(observation) {
        return BurnResult::NoContribution;
    }
    let FamilyObservation::FamilyFields(family) = observation else {
        return BurnResult::NoContribution;
    };
    if family.family != Family::Burn {
        return BurnResult::NoContribution;
    }
    let AssetField::Explicit(asset) = fields.asset else {
        return BurnResult::NoContribution;
    };
    if !equal_asset(asset, selected_asset) {
        return BurnResult::NoContribution;
    }
    let Some(magnitude) = nonnegative_magnitude(fields.value) else {
        return BurnResult::NoContribution;
    };
    let target = BurnTarget::from_bytes(family.value);
    BurnResult::Contribution(make_burn(subject, magnitude, target))
}

pub(crate) fn declaration(observation: FamilyObservation) -> DeclarationResult {
    if !accepted_version(observation) {
        return DeclarationResult::NoDeclaration;
    }
    let FamilyObservation::FamilyFields(family) = observation else {
        return DeclarationResult::NoDeclaration;
    };
    if family.family != Family::Key {
        return DeclarationResult::NoDeclaration;
    }
    DeclarationResult::Word(family.value)
}

const MARKER_PREFIX: [u8; 11] = [
    0xa3, 0x00, 0x68, 0x6f, 0x2e, 0x70, 0x6e, 0x2e, 0x74, 0x2e, 0x6d,
];

pub(crate) fn candidate(script: &[u8]) -> bool {
    if script.first() != Some(&0x6a) {
        return false;
    }
    let Some(opcode) = script.get(1) else {
        return false;
    };
    let (header, length) = match opcode {
        0x00..=0x4b => (2usize, u32::from(*opcode)),
        0x4c => {
            let Some(length) = script.get(2) else {
                return false;
            };
            (3, u32::from(*length))
        }
        0x4d => {
            let (Some(a), Some(b)) = (script.get(2), script.get(3)) else {
                return false;
            };
            (4, u32::from(u16::from_le_bytes([*a, *b])))
        }
        0x4e => {
            let (Some(a), Some(b), Some(c), Some(d)) =
                (script.get(2), script.get(3), script.get(4), script.get(5))
            else {
                return false;
            };
            (6, u32::from_le_bytes([*a, *b, *c, *d]))
        }
        _ => return false,
    };
    if length < 11 || script.len().saturating_sub(header) < 11 {
        return false;
    }
    script[header..header + 11] == MARKER_PREFIX
}

pub(crate) fn candidates(scripts: &[&[u8]]) -> Result<CandidateCount, Unable> {
    let mut count = 0u64;
    let mut sole_index = None;
    for (index, script) in scripts.iter().enumerate() {
        if candidate(script) {
            let index = u64::try_from(index).map_err(|_| Unable::UnrepresentableCount)?;
            count = count.checked_add(1).ok_or(Unable::UnrepresentableCount)?;
            sole_index = (count == 1).then_some(index);
        }
    }
    Ok(CandidateCount { count, sole_index })
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(issuance_eligible(eligible));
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
            assert!(!issuance_eligible(variant));
        }

        let unspendable = OutputFields::new(&[0x6a], AssetField::Explicit(asset), value_one);
        assert!(visible_unit(unspendable, asset));
        assert!(!visible_unit(unspendable, wrong_asset));
        let hidden = OutputFields {
            value: ValueField::Confidential,
            ..unspendable
        };
        assert!(!visible_unit(hidden, asset));
        let padded = OutputFields {
            value: ValueField::Explicit {
                sign: Sign::Positive,
                magnitude: &[0, 0, 1],
            },
            ..unspendable
        };
        assert!(visible_unit(padded, asset));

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
            matches!(burn(subject, zero_fields, observation, asset), BurnResult::Contribution(c) if c.magnitude == zero)
        );
        let wide_fields = OutputFields {
            value: ValueField::Explicit {
                sign: Sign::Positive,
                magnitude: &wide,
            },
            ..unspendable
        };
        let result = burn(subject, wide_fields, observation, asset);
        assert!(
            matches!(result, BurnResult::Contribution(c) if c.subject == subject && c.magnitude == wide && c.target().as_bytes() == &payload)
        );
        assert_eq!(
            burn(subject, wide_fields, observation, wrong_asset,),
            BurnResult::NoContribution
        );
        let key = family(Family::Key, 0, 0, u64::MAX, payload);
        assert_eq!(declaration(key), DeclarationResult::Word(payload));
        assert_eq!(declaration(observation), DeclarationResult::NoDeclaration);

        for kind in [Family::Burn, Family::Key] {
            assert!(accepted_version(family(kind, 0, 0, 0, payload)));
            assert!(accepted_version(family(kind, 0, 0, u64::MAX, payload)));
            assert!(!accepted_version(family(kind, 1, 0, 0, payload)));
            assert!(!accepted_version(family(kind, 0, 1, 0, payload)));
        }
        assert!(accepted_version(family(Family::Marker, 0, 0, 0, payload)));
        assert!(!accepted_version(family(Family::Marker, 0, 0, 1, payload)));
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
        assert!(candidate(&CANONICAL_MARKER));
        assert!(candidate(&unfinished));
        assert!(!candidate(&[0x01, 0x4c, 0x0b, 0xa3]));
        assert_eq!(
            candidates(&[&CANONICAL_MARKER, &unfinished]),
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
            assert!(candidate(script));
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
            assert!(!candidate(script));
        }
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
        let answer = qualify(&request);
        assert!(ptr::eq(answer.basis, &first));
        assert!(ptr::eq(answer.transaction, &request.transaction));
        assert!(same_subject(&answer, &request));
        assert!(
            matches!(answer.outcome, LocalOutcome::Known(LocalValue::Burn(BurnResult::Contribution(c))) if c.subject == subject && c.magnitude == magnitude && c.target().as_bytes() == &payload)
        );
        // (´verif:wpred:boundary´) Explicit and padded zero retain their supplied subject.
        for zero in [&[0][..], &[0, 0, 0][..]] {
            let zero_fields = OutputFields::new(
                &[0x6a],
                AssetField::Explicit(selected_asset),
                ValueField::Explicit {
                    sign: Sign::Positive,
                    magnitude: zero,
                },
            );
            let zero_request = LocalRequest {
                output_fields: Some(zero_fields),
                ..request
            };
            assert!(matches!(qualify(&zero_request).outcome(),
                LocalOutcome::Known(LocalValue::Burn(BurnResult::Contribution(c)))
                    if c.subject() == subject && c.magnitude() == zero && c.target().as_bytes() == &payload));
        }
        let version_request = LocalRequest {
            family_observation: Some(family(Family::Marker, 0, 0, 0, payload)),
            query: Query::FamilyVersion,
            ..request
        };
        assert_eq!(
            qualify(&version_request).outcome(),
            LocalOutcome::Known(LocalValue::Bool(true))
        );

        let missing = LocalRequest {
            family_observation: None,
            ..request
        };
        assert_eq!(
            qualify(&missing).outcome,
            LocalOutcome::Unable(Unable::MissingOperand(MissingOperand::FamilyObservation))
        );
        let not_family = LocalRequest {
            family_observation: Some(FamilyObservation::NotFamily),
            ..request
        };
        assert_eq!(
            qualify(&not_family).outcome,
            LocalOutcome::Known(LocalValue::Burn(BurnResult::NoContribution))
        );
        let other_branch = LocalRequest {
            basis: &second,
            ..request
        };
        let other_answer = qualify(&other_branch);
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
            qualify(&conflict).outcome,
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
                    answer.outcome
                ))
                .is_err()
            );
            let other_magnitude = magnitude;
            let bad = BurnContribution {
                subject,
                target: BurnTarget::from_bytes(payload),
                magnitude: &other_magnitude,
            };
            assert!(!burn_matches(&bad, subject, &magnitude));
        }
    }
}
