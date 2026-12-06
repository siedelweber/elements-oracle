//! Invocation accounting, supplied declaration recognition and lineage warrant checking (´def:winputs:budget´) (´alg:ftotals:account´) (´def:dgrecognize:scope´) (´def:lwguide:scope´).

use core::mem::size_of;
use core::ptr;
use elements_witness_types::{OutputSubject, TransactionId};

use crate::predicates::{
    self, DeclarationResult, FamilyObservation, MissingOperand, Refused, Unable,
};

pub use crate::records::{
    Coordinate, GapValue, NativeOutpoint, PublicationFamily, PublicationValue, RecordRef,
    TokenValue,
};
pub use crate::state::final_records::{
    FinalPublication, FinalRecordChange, FinalRecordLocation, FinalRecordsAnswer, FinalRecordsNeed,
    FinalRecordsOutcome, FinalRecordsRefused, FinalRecordsRequest, FinalRecordsUnable, PriorRecord,
    write_final_records,
};

mod warrant;
#[expect(unused_imports)]
// The crate-private composition entry is reserved for its caller (´sig:lwcheck:call´).
pub(crate) use warrant::check_realization_use_with_budget;
pub use warrant::{
    Applicability, ChargeReason, ClaimBasis, ClaimStatus, CovenantSubject, CoverageRow,
    EnvelopeCoverage, EqualityRole, EvidenceItem, EvidenceKind, Premise, PremisePolicy,
    RealizationAccount, RealizationIdentity, RealizationVerifier, RelianceSubject, SubjectField,
    VerificationReport, VerifiedCoverageRow, VerifierAssociation, VerifierCallCharge,
    WarrantAnswer, WarrantNativeTypes, WarrantNeed, WarrantOutcome, WarrantRefused, WarrantRequest,
    check_realization_use,
};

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

    #[cfg_attr(not(test), expect(dead_code))] // The private writer only emits on success (´alg:ftotals:account´).
    pub(crate) fn release_output(&mut self, amount: usize) {
        let amount = u64::try_from(amount).expect("reserved amount fits u64");
        self.usage.output_bytes = self
            .usage
            .output_bytes
            .checked_sub(amount)
            .expect("output release exceeds reservation");
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SuppliedDeclarationRequest<'a, B> {
    pub basis: &'a B,
    pub transaction: TransactionId,
    pub subject: OutputSubject,
    pub observation: Option<FamilyObservation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FamilyVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SuppliedDeclarationMatch {
    version: FamilyVersion,
    word: [u8; 32],
}

impl SuppliedDeclarationMatch {
    pub const fn version(&self) -> &FamilyVersion {
        &self.version
    }

    pub const fn word(&self) -> &[u8; 32] {
        &self.word
    }

    pub const fn namespace(&self) -> &'static [u8; 8] {
        b"o.pn.t.k"
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SuppliedDeclarationOutcome {
    Matched(SuppliedDeclarationMatch),
    NoDeclaration,
    Refused(Refused),
    Unable(Unable),
}

#[derive(Clone, Copy, Debug)]
pub struct SuppliedDeclarationAnswer<'r, 'a, B> {
    request: &'r SuppliedDeclarationRequest<'a, B>,
    usage: LocalUsage,
    outcome: SuppliedDeclarationOutcome,
}

impl<'r, 'a, B> SuppliedDeclarationAnswer<'r, 'a, B> {
    pub const fn request(&self) -> &'r SuppliedDeclarationRequest<'a, B> {
        self.request
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    pub const fn outcome(&self) -> SuppliedDeclarationOutcome {
        self.outcome
    }
}

fn same_declaration_grounds<B>(
    answer: &SuppliedDeclarationAnswer<'_, '_, B>,
    request: &SuppliedDeclarationRequest<'_, B>,
) -> bool {
    if !ptr::eq(answer.request, request) {
        return false;
    }
    let SuppliedDeclarationOutcome::Matched(found) = answer.outcome else {
        return true;
    };
    let Some(FamilyObservation::FamilyFields(fields)) = request.observation else {
        return false;
    };
    found.version
        == FamilyVersion {
            major: fields.major,
            minor: fields.minor,
            patch: fields.patch,
        }
        && found.word == fields.value
        && fields.family == predicates::Family::Key
}

fn make_declaration_answer<'r, 'a, B>(
    request: &'r SuppliedDeclarationRequest<'a, B>,
    retained: &'r SuppliedDeclarationRequest<'a, B>,
    usage: LocalUsage,
    outcome: SuppliedDeclarationOutcome,
) -> SuppliedDeclarationAnswer<'r, 'a, B> {
    let answer = SuppliedDeclarationAnswer {
        request: retained,
        usage,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_declaration_grounds(&answer, request));
    answer
}

fn declaration_input_bytes<B>(
    request: &SuppliedDeclarationRequest<'_, B>,
) -> Result<usize, MeterFault> {
    let sizes = [
        32usize,
        32,
        8,
        1,
        match request.observation {
            None => 0,
            Some(FamilyObservation::NotFamily) => 1,
            Some(FamilyObservation::FamilyFields(_)) => 58,
        },
    ];
    sizes.into_iter().try_fold(0usize, |total, size| {
        total
            .checked_add(size)
            .ok_or(MeterFault::Unrepresentable(Dimension::InputBytes))
    })
}

// Copies of the concrete roles, one request and answer, observation, match,
// budget, predicate result and fixed locals fit below this sum plus its
// 256-byte call-frame margin (´alg:dgvalues:charge´).
fn declaration_stack_bound<B>() -> Result<usize, MeterFault> {
    let sizes = [
        size_of::<SuppliedDeclarationRequest<'_, B>>(),
        size_of::<SuppliedDeclarationAnswer<'_, '_, B>>(),
        size_of::<FamilyObservation>(),
        size_of::<SuppliedDeclarationMatch>(),
        size_of::<FamilyVersion>(),
        size_of::<LocalBudget>(),
        size_of::<TransactionId>(),
        size_of::<OutputSubject>(),
        size_of::<DeclarationResult>(),
        256,
    ];
    sizes.into_iter().try_fold(0usize, |total, size| {
        total
            .checked_add(size)
            .ok_or(MeterFault::Unrepresentable(Dimension::TemporaryBytes))
    })
}

pub fn recognize_supplied_declaration<'r, 'a, B>(
    request: &'r SuppliedDeclarationRequest<'a, B>,
    ceilings: LocalCeilings,
) -> SuppliedDeclarationAnswer<'r, 'a, B> {
    let mut budget = LocalBudget::new(ceilings);
    recognize_supplied_declaration_with_budget(request, &mut budget)
}

pub(crate) fn recognize_supplied_declaration_with_budget<'r, 'a, B>(
    request: &'r SuppliedDeclarationRequest<'a, B>,
    budget: &mut LocalBudget,
) -> SuppliedDeclarationAnswer<'r, 'a, B> {
    let outcome = recognize_declaration_inner(request, budget);
    make_declaration_answer(request, request, budget.usage(), outcome)
}

fn recognize_declaration_inner<B>(
    request: &SuppliedDeclarationRequest<'_, B>,
    budget: &mut LocalBudget,
) -> SuppliedDeclarationOutcome {
    let mut run = || -> Result<SuppliedDeclarationOutcome, Unable> {
        let input = declaration_input_bytes(request).map_err(Unable::from)?;
        budget.input(input).map_err(Unable::from)?;
        let bound = declaration_stack_bound::<B>().map_err(Unable::from)?;
        budget.reserve_temp(bound).map_err(Unable::from)?;
        let outcome = calculate_declaration(request, budget);
        budget.release_temp(bound);
        outcome
    };
    match run() {
        Ok(outcome) => outcome,
        Err(unable) => SuppliedDeclarationOutcome::Unable(unable),
    }
}

/// # Panics
///
/// Panics only if the existing declaration predicate reports a word for a
/// non-family observation, which its own contract cannot arrange.
fn calculate_declaration<B>(
    request: &SuppliedDeclarationRequest<'_, B>,
    budget: &mut LocalBudget,
) -> Result<SuppliedDeclarationOutcome, Unable> {
    budget.reserve_work(1).map_err(Unable::from)?;
    if !predicates::compare_role(
        request.transaction.as_bytes(),
        request.subject.transaction.as_bytes(),
        budget,
    )
    .map_err(Unable::from)?
    {
        return Ok(SuppliedDeclarationOutcome::Refused(
            Refused::ConflictingSubject,
        ));
    }
    budget.reserve_work(1).map_err(Unable::from)?;
    let Some(observation) = request.observation.as_ref() else {
        return Ok(SuppliedDeclarationOutcome::Unable(Unable::MissingOperand(
            MissingOperand::FamilyObservation,
        )));
    };
    budget
        .reserve_work(size_of::<FamilyObservation>())
        .map_err(Unable::from)?;
    let observation = *observation;
    let declared = predicates::declaration(observation, budget).map_err(Unable::from)?;
    budget.reserve_work(1).map_err(Unable::from)?;
    match declared {
        DeclarationResult::NoDeclaration => Ok(SuppliedDeclarationOutcome::NoDeclaration),
        DeclarationResult::Word(word) => {
            budget.reserve_work(25).map_err(Unable::from)?;
            let FamilyObservation::FamilyFields(fields) = observation else {
                unreachable!("word without family fields")
            };
            Ok(SuppliedDeclarationOutcome::Matched(
                SuppliedDeclarationMatch {
                    version: FamilyVersion {
                        major: fields.major,
                        minor: fields.minor,
                        patch: fields.patch,
                    },
                    word,
                },
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::{
        AssumedFixtureBasis, Family, FamilyFields, FamilyObservation, LocalOutcome, LocalRequest,
        LocalValue, Query, Unable, candidate, qualify, qualify_with_budget,
    };
    use crate::state::{GrossOutcome, GrossRequest, GrossUnable, PriorTotal, prepare_with_budget};
    use elements_witness_types::{BlockHash, TransactionId};

    fn declaration_ceilings() -> LocalCeilings {
        LocalCeilings {
            input_bytes: u64::MAX,
            work_units: u64::MAX,
            temporary_bytes: u64::MAX,
            resident_bytes: u64::MAX,
            output_bytes: u64::MAX,
        }
    }

    fn key(major: u64, minor: u64, patch: u64, word: [u8; 32]) -> FamilyObservation {
        FamilyObservation::FamilyFields(FamilyFields {
            family: Family::Key,
            major,
            minor,
            patch,
            value: word,
        })
    }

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

        let claims = ["supplied predecessor coverage"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let asset = elements_witness_types::NativeAsset::from_bytes([2; 32]);
        let priors = [(asset, PriorTotal::Absent)];
        let request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &[],
        };
        let mut shared = LocalBudget::new(LocalCeilings {
            input_bytes: 33,
            work_units: u64::MAX,
            temporary_bytes: u64::MAX,
            resident_bytes: u64::MAX,
            output_bytes: u64::MAX,
        });
        assert!(matches!(
            prepare_with_budget(&request, &mut shared),
            GrossOutcome::Prepared(_)
        ));
        let first = shared.usage();
        assert_eq!(first.input_bytes, 33);
        assert!(matches!(
            prepare_with_budget(&request, &mut shared),
            GrossOutcome::Unable(GrossUnable::Exhausted(Dimension::InputBytes))
        ));
        assert_eq!(shared.usage().input_bytes, first.input_bytes);
        assert_eq!(shared.usage().work_units, first.work_units);
        assert!(shared.usage().temporary_high_water >= first.temporary_high_water);
    }

    /// ´test:unit:supplied-declaration-retains-subject´
    #[test]
    fn supplied_declaration_retains_subject() {
        // (´verif:dgvalues:subjects´)
        let claims = ["output association", "branch applicability"];
        let first = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let second = AssumedFixtureBasis::assume(BlockHash::from_bytes([2; 32]), &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let original = SuppliedDeclarationRequest {
            basis: &first,
            transaction,
            subject: OutputSubject::new(transaction, 4),
            observation: Some(key(0, 0, 0, [5; 32])),
        };
        let answer = recognize_supplied_declaration(&original, declaration_ceilings());
        assert!(ptr::eq(answer.request(), &original));
        assert!(ptr::eq(answer.request().basis, &first));
        assert_eq!(answer.request().subject.index, 4);
        assert!(matches!(
            answer.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));

        let other_branch = SuppliedDeclarationRequest {
            basis: &second,
            ..original
        };
        let branch_answer = recognize_supplied_declaration(&other_branch, declaration_ceilings());
        assert!(ptr::eq(branch_answer.request(), &other_branch));
        assert!(ptr::eq(branch_answer.request().basis, &second));
        assert!(matches!(
            branch_answer.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));

        let other_output = SuppliedDeclarationRequest {
            subject: OutputSubject::new(transaction, 9),
            ..original
        };
        let output_answer = recognize_supplied_declaration(&other_output, declaration_ceilings());
        assert!(ptr::eq(output_answer.request(), &other_output));
        assert_eq!(output_answer.request().subject.index, 9);

        let conflict = SuppliedDeclarationRequest {
            subject: OutputSubject::new(TransactionId::from_bytes([4; 32]), 4),
            ..original
        };
        assert_eq!(
            recognize_supplied_declaration(&conflict, declaration_ceilings()).outcome(),
            SuppliedDeclarationOutcome::Refused(Refused::ConflictingSubject)
        );
    }

    /// # Panics
    ///
    /// Panics only if an accepted Key version does not match, which the
    /// declaration predicate cannot arrange.
    /// ´test:unit:supplied-declaration-retains-version-and-word´
    #[test]
    fn supplied_declaration_retains_version_and_word() {
        // (´verif:dgvalues:versions´)
        let claims = ["output association", "branch applicability"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let word = core::array::from_fn(|i| i as u8);
        let request = SuppliedDeclarationRequest {
            basis: &basis,
            transaction,
            subject: OutputSubject::new(transaction, 6),
            observation: Some(key(0, 0, 0, word)),
        };
        for patch in [0, u64::MAX] {
            let current = SuppliedDeclarationRequest {
                observation: Some(key(0, 0, patch, word)),
                ..request
            };
            let SuppliedDeclarationOutcome::Matched(found) =
                recognize_supplied_declaration(&current, declaration_ceilings()).outcome()
            else {
                panic!("accepted key version did not match")
            };
            assert_eq!(
                found.version(),
                &FamilyVersion {
                    major: 0,
                    minor: 0,
                    patch
                }
            );
            assert_eq!(found.word(), &word);
            assert_eq!(found.namespace(), b"o.pn.t.k");
        }
        for (major, minor) in [(1, 0), (0, 1)] {
            let current = SuppliedDeclarationRequest {
                observation: Some(key(major, minor, 0, word)),
                ..request
            };
            assert_eq!(
                recognize_supplied_declaration(&current, declaration_ceilings()).outcome(),
                SuppliedDeclarationOutcome::NoDeclaration
            );
        }
        let burn = SuppliedDeclarationRequest {
            observation: Some(FamilyObservation::FamilyFields(FamilyFields {
                family: Family::Burn,
                major: 0,
                minor: 0,
                patch: 0,
                value: word,
            })),
            ..request
        };
        assert_eq!(
            recognize_supplied_declaration(&burn, declaration_ceilings()).outcome(),
            SuppliedDeclarationOutcome::NoDeclaration
        );
    }

    /// ´test:unit:supplied-declaration-distinguishes-outcomes´
    #[test]
    fn supplied_declaration_distinguishes_outcomes() {
        // (´verif:dgvalues:outcomes´)
        let claims = ["output association", "branch applicability"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let request = SuppliedDeclarationRequest {
            basis: &basis,
            transaction,
            subject: OutputSubject::new(transaction, 3),
            observation: Some(FamilyObservation::NotFamily),
        };
        let negative = recognize_supplied_declaration(&request, declaration_ceilings());
        assert_eq!(
            negative.outcome(),
            SuppliedDeclarationOutcome::NoDeclaration
        );
        assert!(ptr::eq(negative.request(), &request));
        assert_eq!(negative.usage().input_bytes, 74);

        let missing = SuppliedDeclarationRequest {
            observation: None,
            ..request
        };
        let unable = recognize_supplied_declaration(&missing, declaration_ceilings());
        assert_eq!(
            unable.outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::MissingOperand(
                MissingOperand::FamilyObservation
            ))
        );
        assert!(ptr::eq(unable.request(), &missing));
        assert_eq!(unable.usage().input_bytes, 73);

        let second = SuppliedDeclarationRequest {
            subject: OutputSubject::new(transaction, 7),
            observation: Some(key(0, 0, 0, [9; 32])),
            ..request
        };
        let matched = recognize_supplied_declaration(&second, declaration_ceilings());
        assert!(ptr::eq(matched.request(), &second));
        assert!(matches!(
            matched.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));
    }

    /// ´test:unit:supplied-declaration-shares-budget´
    #[test]
    fn supplied_declaration_shares_budget() {
        // (´verif:dgvalues:budget´)
        let claims = ["output association", "branch applicability"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let request = SuppliedDeclarationRequest {
            basis: &basis,
            transaction,
            subject: OutputSubject::new(transaction, 4),
            observation: Some(key(0, 0, 0, [8; 32])),
        };
        let generous = declaration_ceilings();
        let normal = recognize_supplied_declaration(&request, generous);
        assert!(matches!(
            normal.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));
        assert_eq!(normal.usage().input_bytes, 131);
        assert_eq!(normal.usage().temporary_bytes, 0);
        assert_eq!(normal.usage().resident_bytes, 0);
        assert_eq!(normal.usage().output_bytes, 0);
        let no_input = LocalCeilings {
            input_bytes: 130,
            ..generous
        };
        assert_eq!(
            recognize_supplied_declaration(&request, no_input).outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::ExhaustedDimension(Dimension::InputBytes))
        );
        let no_temp = LocalCeilings {
            temporary_bytes: 0,
            ..generous
        };
        assert_eq!(
            recognize_supplied_declaration(&request, no_temp).outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::ExhaustedDimension(
                Dimension::TemporaryBytes
            ))
        );
        let no_work = LocalCeilings {
            work_units: 0,
            ..generous
        };
        assert_eq!(
            recognize_supplied_declaration(&request, no_work).outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::ExhaustedDimension(Dimension::WorkUnits))
        );
        let late_work = LocalCeilings {
            work_units: normal.usage().work_units - 1,
            ..generous
        };
        let late = recognize_supplied_declaration(&request, late_work);
        assert_eq!(
            late.outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::ExhaustedDimension(Dimension::WorkUnits))
        );
        assert_eq!(late.usage().temporary_bytes, 0);

        let mut shared = LocalBudget::new(LocalCeilings {
            input_bytes: 3 + 131 + 130,
            temporary_bytes: declaration_stack_bound::<AssumedFixtureBasis<'_>>().unwrap() as u64
                + 7,
            ..generous
        });
        shared.input(3).unwrap();
        shared.reserve_work(5).unwrap();
        shared.reserve_temp(7).unwrap();
        let first = recognize_supplied_declaration_with_budget(&request, &mut shared);
        assert!(matches!(
            first.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));
        assert_eq!(first.usage().input_bytes, 134);
        assert_eq!(first.usage().temporary_bytes, 7);
        assert_eq!(
            first.usage().temporary_high_water,
            shared.ceilings().temporary_bytes
        );
        let second = recognize_supplied_declaration_with_budget(&request, &mut shared);
        assert_eq!(
            second.outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::ExhaustedDimension(Dimension::InputBytes))
        );
        assert_eq!(second.usage().input_bytes, 134);
        assert_eq!(second.usage().temporary_bytes, 7);
        assert_eq!(second.usage().work_units, first.usage().work_units);
        assert_eq!(
            second.usage().temporary_high_water,
            first.usage().temporary_high_water
        );

        let mut overflow = LocalBudget::new(generous);
        overflow.usage.work_units = u64::MAX;
        let over = recognize_supplied_declaration_with_budget(&request, &mut overflow);
        assert_eq!(
            over.outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::UnrepresentableCharge(Dimension::WorkUnits))
        );
        assert_eq!(over.usage().temporary_bytes, 0);
    }

    /// ´test:unit:supplied-declaration-checks-local-grounds´
    #[test]
    fn supplied_declaration_checks_local_grounds() {
        // (´verif:dgvalues:assertion´)
        let claims = ["output association", "branch applicability"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let transaction = TransactionId::from_bytes([3; 32]);
        let word = [7; 32];
        let request = SuppliedDeclarationRequest {
            basis: &basis,
            transaction,
            subject: OutputSubject::new(transaction, 2),
            observation: Some(key(0, 0, 4, word)),
        };
        let other = SuppliedDeclarationRequest {
            subject: OutputSubject::new(transaction, 3),
            ..request
        };
        let matched = SuppliedDeclarationOutcome::Matched(SuppliedDeclarationMatch {
            version: FamilyVersion {
                major: 0,
                minor: 0,
                patch: 4,
            },
            word,
        });
        let usage = LocalUsage::default();
        let wrong_request = SuppliedDeclarationAnswer {
            request: &other,
            usage,
            outcome: matched,
        };
        assert!(!same_declaration_grounds(&wrong_request, &request));
        let wrong_version = SuppliedDeclarationOutcome::Matched(SuppliedDeclarationMatch {
            version: FamilyVersion {
                major: 0,
                minor: 0,
                patch: 5,
            },
            word,
        });
        let wrong_word = SuppliedDeclarationOutcome::Matched(SuppliedDeclarationMatch {
            version: FamilyVersion {
                major: 0,
                minor: 0,
                patch: 4,
            },
            word: [6; 32],
        });
        for outcome in [wrong_version, wrong_word] {
            assert!(!same_declaration_grounds(
                &SuppliedDeclarationAnswer {
                    request: &request,
                    usage,
                    outcome
                },
                &request
            ));
        }
        #[cfg(debug_assertions)]
        {
            assert!(
                std::panic::catch_unwind(|| {
                    make_declaration_answer(&request, &other, usage, matched)
                })
                .is_err()
            );
            for outcome in [wrong_version, wrong_word] {
                assert!(
                    std::panic::catch_unwind(|| {
                        make_declaration_answer(&request, &request, usage, outcome)
                    })
                    .is_err()
                );
            }
        }
    }
}
