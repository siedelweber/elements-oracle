//! Supplied declaration, lineage warrant and selection checks (´def:dgrecognize:scope´) (´def:lwguide:scope´) (´def:scguide:scope´).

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
pub use warrant::{
    Applicability, ClaimBasis, ClaimStatus, CovenantSubject, CoverageRow, EnvelopeCoverage,
    EvidenceItem, EvidenceKind, Premise, PremisePolicy, RealizationAccount, RealizationIdentity,
    RealizationVerifier, RelianceSubject, SubjectField, VerificationReport, VerifiedCoverageRow,
    VerifierAssociation, WarrantAnswer, WarrantNativeTypes, WarrantNeed, WarrantOutcome,
    WarrantRefused, WarrantRequest, check_realization_use,
};

mod selection;
pub use selection::{
    AvailableSelectionBasis, ClaimAssociation, ClaimValues, MarkerSelection, ScopeAssociation,
    SelectionChange, SelectionCheck, SelectionClaim, SelectionIntent, SelectionLocation,
    SelectionNativeTypes, SelectionNeed, SelectionOutcome, SelectionRefused, SelectionRole,
    SelectionSupport, SelectionSupportStatus, SelectionValues, check_selection,
};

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
    outcome: SuppliedDeclarationOutcome,
}

impl<'r, 'a, B> SuppliedDeclarationAnswer<'r, 'a, B> {
    pub const fn request(&self) -> &'r SuppliedDeclarationRequest<'a, B> {
        self.request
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
    outcome: SuppliedDeclarationOutcome,
) -> SuppliedDeclarationAnswer<'r, 'a, B> {
    let answer = SuppliedDeclarationAnswer {
        request: retained,
        outcome,
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_declaration_grounds(&answer, request));
    answer
}

pub fn recognize_supplied_declaration<'r, 'a, B>(
    request: &'r SuppliedDeclarationRequest<'a, B>,
) -> SuppliedDeclarationAnswer<'r, 'a, B> {
    // (´sig:dgvalues:call´) A semantic mismatch is checked before the optional observation.
    let outcome = if !predicates::compare_role(
        request.transaction.as_bytes(),
        request.subject.transaction.as_bytes(),
    ) {
        SuppliedDeclarationOutcome::Refused(Refused::ConflictingSubject)
    } else {
        match request.observation {
            None => SuppliedDeclarationOutcome::Unable(Unable::MissingOperand(
                MissingOperand::FamilyObservation,
            )),
            Some(observation) => match predicates::declaration(observation) {
                DeclarationResult::NoDeclaration => SuppliedDeclarationOutcome::NoDeclaration,
                DeclarationResult::Word(word) => {
                    let FamilyObservation::FamilyFields(fields) = observation else {
                        unreachable!("word without family fields")
                    };
                    SuppliedDeclarationOutcome::Matched(SuppliedDeclarationMatch {
                        version: FamilyVersion {
                            major: fields.major,
                            minor: fields.minor,
                            patch: fields.patch,
                        },
                        word,
                    })
                }
            },
        }
    };
    make_declaration_answer(request, request, outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::{AssumedFixtureBasis, Family, FamilyFields, FamilyObservation};
    use elements_witness_types::{BlockHash, TransactionId};

    fn key(major: u64, minor: u64, patch: u64, word: [u8; 32]) -> FamilyObservation {
        FamilyObservation::FamilyFields(FamilyFields {
            family: Family::Key,
            major,
            minor,
            patch,
            value: word,
        })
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
        let answer = recognize_supplied_declaration(&original);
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
        let branch_answer = recognize_supplied_declaration(&other_branch);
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
        let output_answer = recognize_supplied_declaration(&other_output);
        assert!(ptr::eq(output_answer.request(), &other_output));
        assert_eq!(output_answer.request().subject.index, 9);

        let conflict = SuppliedDeclarationRequest {
            subject: OutputSubject::new(TransactionId::from_bytes([4; 32]), 4),
            ..original
        };
        assert_eq!(
            recognize_supplied_declaration(&conflict).outcome(),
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
                recognize_supplied_declaration(&current).outcome()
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
                recognize_supplied_declaration(&current).outcome(),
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
            recognize_supplied_declaration(&burn).outcome(),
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
        let negative = recognize_supplied_declaration(&request);
        assert_eq!(
            negative.outcome(),
            SuppliedDeclarationOutcome::NoDeclaration
        );
        assert!(ptr::eq(negative.request(), &request));

        let missing = SuppliedDeclarationRequest {
            observation: None,
            ..request
        };
        let unable = recognize_supplied_declaration(&missing);
        assert_eq!(
            unable.outcome(),
            SuppliedDeclarationOutcome::Unable(Unable::MissingOperand(
                MissingOperand::FamilyObservation
            ))
        );
        assert!(ptr::eq(unable.request(), &missing));

        let second = SuppliedDeclarationRequest {
            subject: OutputSubject::new(transaction, 7),
            observation: Some(key(0, 0, 0, [9; 32])),
            ..request
        };
        let matched = recognize_supplied_declaration(&second);
        assert!(ptr::eq(matched.request(), &second));
        assert!(matches!(
            matched.outcome(),
            SuppliedDeclarationOutcome::Matched(_)
        ));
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
        let wrong_request = SuppliedDeclarationAnswer {
            request: &other,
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
                    outcome
                },
                &request
            ));
        }
        #[cfg(debug_assertions)]
        {
            assert!(
                std::panic::catch_unwind(|| { make_declaration_answer(&request, &other, matched) })
                    .is_err()
            );
            for outcome in [wrong_version, wrong_word] {
                assert!(
                    std::panic::catch_unwind(|| {
                        make_declaration_answer(&request, &request, outcome)
                    })
                    .is_err()
                );
            }
        }
    }
}
