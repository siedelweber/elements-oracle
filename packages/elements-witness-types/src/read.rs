//! Borrowed native-read questions and observations (´reg:neguide:modules´).

use crate::{BlockHash, TransactionId};

/// Owner-supplied native read roles and their complete value comparisons (´def:nevalues:roles´), (´conv:nevalues:equality´).
pub trait NativeReadRoles {
    /// Complete retrievable configuration identity (´def:nevalues:roles´), (´conv:nevalues:equality´).
    type ConfigurationIdentity: ?Sized;
    /// Complete applicable chain, configuration and place association (´def:nevalues:roles´), (´conv:nevalues:equality´).
    type Association: ?Sized;
    /// Extent and basis of a not-found search (´def:nevalues:roles´), (´expl:nevalues:outcomes´).
    type SearchContext: ?Sized;
    /// Owner-supplied refusal cause (´def:nevalues:roles´), (´expl:nevalues:outcomes´).
    type Refusal: ?Sized;
    /// Owner-supplied unmet acquisition obligation (´def:nevalues:roles´), (´expl:nevalues:outcomes´).
    type AcquisitionObligation: ?Sized;

    /// Compare complete configuration identities as values (´conv:nevalues:equality´).
    fn same_configuration(
        left: &Self::ConfigurationIdentity,
        right: &Self::ConfigurationIdentity,
    ) -> bool;

    /// Compare complete associations as values (´conv:nevalues:equality´).
    fn same_association(left: &Self::Association, right: &Self::Association) -> bool;
}

/// The native subject named by a read question (´tab:nevalues:views´).
pub enum ReadSubject<'a, R: NativeReadRoles> {
    /// A transaction named by its native identity (´tab:nevalues:views´).
    Transaction(
        /// The transaction identity in native byte order (´schema:nevalues:views´).
        TransactionId,
    ),
    /// A header named by its native block hash (´tab:nevalues:views´).
    Header(
        /// The block hash in native byte order (´schema:nevalues:views´).
        BlockHash,
    ),
    /// A transaction's inclusion in one containing block (´tab:nevalues:views´).
    Inclusion {
        /// The included transaction identity (´tab:nevalues:views´).
        transaction: TransactionId,
        /// The containing block hash (´tab:nevalues:views´).
        block: BlockHash,
    },
    /// An owner-supplied complete configuration identity (´tab:nevalues:views´).
    Configuration(
        /// The borrowed configuration identity (´conv:nevalues:equality´).
        &'a R::ConfigurationIdentity,
    ),
}

/// A read question with its complete supplied association (´tab:nevalues:views´).
pub struct ReadNeed<'a, R: NativeReadRoles> {
    /// The exact native subject requested (´tab:nevalues:views´).
    pub subject: ReadSubject<'a, R>,
    /// The complete supplied association for this question (´tab:nevalues:views´).
    pub association: &'a R::Association,
}

/// The outcome reported for a supplied read question (´tab:nevalues:views´), (´expl:nevalues:outcomes´).
pub enum ReadObservation<'a, R: NativeReadRoles> {
    /// Complete supplied content, without native interpretation (´pre:nevalues:bytes´).
    Bytes(
        /// The original borrowed content bytes (´tab:nevalues:views´).
        &'a [u8],
    ),
    /// A not-found observation scoped to its reported search context (´expl:nevalues:outcomes´).
    NotFound {
        /// The precise search extent and basis observed (´expl:nevalues:outcomes´).
        search: &'a R::SearchContext,
    },
    /// A typed owner-supplied refusal (´expl:nevalues:outcomes´).
    Refused {
        /// The refusal cause without conversion (´expl:nevalues:outcomes´).
        cause: &'a R::Refusal,
    },
    /// An unmet acquisition obligation (´expl:nevalues:outcomes´).
    Unavailable {
        /// The obligation still awaiting acquisition (´expl:nevalues:outcomes´).
        obligation: &'a R::AcquisitionObligation,
    },
}

/// An observation retained with the question its supplier reports answering (´tab:nevalues:views´).
pub struct ReadAnswer<'a, R: NativeReadRoles> {
    /// The question this supplier reports answering (´expl:nevalues:outcomes´).
    pub need: &'a ReadNeed<'a, R>,
    /// The unchanged outcome for that reported question (´expl:nevalues:outcomes´).
    pub observation: ReadObservation<'a, R>,
}

impl<R: NativeReadRoles> ReadAnswer<'_, R> {
    /// Compare the reported question with a requested question, without interpreting the observation (´sig:nevalues:association´), (´alg:nevalues:association´).
    pub fn corresponds_to(&self, requested: &ReadNeed<'_, R>) -> bool {
        let same_subject = match (&requested.subject, &self.need.subject) {
            (ReadSubject::Transaction(left), ReadSubject::Transaction(right)) => left == right,
            (ReadSubject::Header(left), ReadSubject::Header(right)) => left == right,
            (
                ReadSubject::Inclusion {
                    transaction: left_transaction,
                    block: left_block,
                },
                ReadSubject::Inclusion {
                    transaction: right_transaction,
                    block: right_block,
                },
            ) => left_transaction == right_transaction && left_block == right_block,
            (ReadSubject::Configuration(left), ReadSubject::Configuration(right)) => {
                R::same_configuration(left, right)
            }
            _ => false,
        };

        same_subject && R::same_association(requested.association, self.need.association)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Configuration([u8; 3]);

    struct Association {
        chain: u8,
        configuration: u8,
        place: u8,
    }

    struct SearchContext(u8);
    struct Refusal(u8);
    struct AcquisitionObligation(u8);

    struct Fixture;

    impl NativeReadRoles for Fixture {
        type ConfigurationIdentity = Configuration;
        type Association = Association;
        type SearchContext = SearchContext;
        type Refusal = Refusal;
        type AcquisitionObligation = AcquisitionObligation;

        fn same_configuration(left: &Configuration, right: &Configuration) -> bool {
            left.0 == right.0
        }

        fn same_association(left: &Association, right: &Association) -> bool {
            left.chain == right.chain
                && left.configuration == right.configuration
                && left.place == right.place
        }
    }

    /// ´test:unit:read-subject-identity-and-variant´
    #[test]
    fn read_subject_identity_and_variant() {
        // (´verif:nevalues:cases´)
        let association = Association {
            chain: 1,
            configuration: 2,
            place: 3,
        };
        let other_place = Association {
            chain: 1,
            configuration: 2,
            place: 4,
        };
        let transaction_bytes = core::array::from_fn(|i| i as u8);
        let block_bytes = core::array::from_fn(|i| (i as u8).wrapping_add(32));
        let reversed_transaction = core::array::from_fn(|i| transaction_bytes[31 - i]);
        let transaction = TransactionId::from_bytes(transaction_bytes);
        let block = BlockHash::from_bytes(block_bytes);
        let reported = ReadNeed::<Fixture> {
            subject: ReadSubject::Transaction(transaction),
            association: &association,
        };
        let answer = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Bytes(&[]),
        };
        let equal = ReadNeed {
            subject: ReadSubject::Transaction(TransactionId::from_bytes(transaction_bytes)),
            association: &association,
        };
        assert!(answer.corresponds_to(&equal));
        let changed_transaction_place = ReadNeed {
            subject: ReadSubject::Transaction(transaction),
            association: &other_place,
        };
        assert!(!answer.corresponds_to(&changed_transaction_place));
        let reversed = ReadNeed {
            subject: ReadSubject::Transaction(TransactionId::from_bytes(reversed_transaction)),
            association: &association,
        };
        assert!(!answer.corresponds_to(&reversed));
        let header_with_equal_bytes = ReadNeed {
            subject: ReadSubject::Header(BlockHash::from_bytes(transaction_bytes)),
            association: &association,
        };
        assert!(!answer.corresponds_to(&header_with_equal_bytes));
        let configuration = Configuration([7, 8, 9]);
        let configuration_against_transaction = ReadNeed {
            subject: ReadSubject::Configuration(&configuration),
            association: &association,
        };
        assert!(!answer.corresponds_to(&configuration_against_transaction));

        let reported_inclusion = ReadNeed::<Fixture> {
            subject: ReadSubject::Inclusion { transaction, block },
            association: &association,
        };
        let inclusion_answer = ReadAnswer {
            need: &reported_inclusion,
            observation: ReadObservation::Bytes(&[]),
        };
        let equal_inclusion = ReadNeed {
            subject: ReadSubject::Inclusion { transaction, block },
            association: &association,
        };
        assert!(inclusion_answer.corresponds_to(&equal_inclusion));
        let changed_inclusion_place = ReadNeed {
            subject: ReadSubject::Inclusion { transaction, block },
            association: &other_place,
        };
        assert!(!inclusion_answer.corresponds_to(&changed_inclusion_place));
        let changed_transaction = ReadNeed {
            subject: ReadSubject::Inclusion {
                transaction: TransactionId::from_bytes(reversed_transaction),
                block,
            },
            association: &association,
        };
        assert!(!inclusion_answer.corresponds_to(&changed_transaction));
        let changed_block = ReadNeed {
            subject: ReadSubject::Inclusion {
                transaction,
                block: BlockHash::from_bytes(transaction_bytes),
            },
            association: &association,
        };
        assert!(!inclusion_answer.corresponds_to(&changed_block));

        let reported_header = ReadNeed::<Fixture> {
            subject: ReadSubject::Header(block),
            association: &association,
        };
        let header_answer = ReadAnswer {
            need: &reported_header,
            observation: ReadObservation::Bytes(&[]),
        };
        let equal_header = ReadNeed {
            subject: ReadSubject::Header(BlockHash::from_bytes(block_bytes)),
            association: &association,
        };
        assert!(header_answer.corresponds_to(&equal_header));
        let changed_header_place = ReadNeed {
            subject: ReadSubject::Header(block),
            association: &other_place,
        };
        assert!(!header_answer.corresponds_to(&changed_header_place));
        let reversed_block = ReadNeed {
            subject: ReadSubject::Header(BlockHash::from_bytes(core::array::from_fn(|i| {
                block_bytes[31 - i]
            }))),
            association: &association,
        };
        assert!(!header_answer.corresponds_to(&reversed_block));
    }

    /// ´test:unit:read-opaque-configuration-and-association´
    #[test]
    fn read_opaque_configuration_and_association() {
        // (´verif:nevalues:cases´)
        let reported_configuration = Configuration([7, 8, 9]);
        let requested_configuration = Configuration([7, 8, 9]);
        let other_configuration = Configuration([7, 8, 10]);
        let reported_association = Association {
            chain: 1,
            configuration: 2,
            place: 3,
        };
        let requested_association = Association {
            chain: 1,
            configuration: 2,
            place: 3,
        };
        assert!(!core::ptr::eq(
            &reported_configuration,
            &requested_configuration
        ));
        assert!(!core::ptr::eq(
            &reported_association,
            &requested_association
        ));
        let reported = ReadNeed::<Fixture> {
            subject: ReadSubject::Configuration(&reported_configuration),
            association: &reported_association,
        };
        let answer = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Bytes(&[]),
        };
        let equal = ReadNeed {
            subject: ReadSubject::Configuration(&requested_configuration),
            association: &requested_association,
        };
        assert!(answer.corresponds_to(&equal));
        let changed_configuration = ReadNeed {
            subject: ReadSubject::Configuration(&other_configuration),
            association: &requested_association,
        };
        assert!(!answer.corresponds_to(&changed_configuration));
        let other_chain = Association {
            chain: 4,
            configuration: 2,
            place: 3,
        };
        let changed_chain = ReadNeed {
            subject: ReadSubject::Configuration(&requested_configuration),
            association: &other_chain,
        };
        assert!(!answer.corresponds_to(&changed_chain));
        let other_association_configuration = Association {
            chain: 1,
            configuration: 4,
            place: 3,
        };
        let changed_association_configuration = ReadNeed {
            subject: ReadSubject::Configuration(&requested_configuration),
            association: &other_association_configuration,
        };
        assert!(!answer.corresponds_to(&changed_association_configuration));
        let other_place = Association {
            chain: 1,
            configuration: 2,
            place: 4,
        };
        let changed_place = ReadNeed {
            subject: ReadSubject::Configuration(&requested_configuration),
            association: &other_place,
        };
        assert!(!answer.corresponds_to(&changed_place));
    }

    /// ´test:unit:read-outcomes-retain-their-payloads´
    #[test]
    fn read_outcomes_retain_their_payloads() {
        // (´verif:nevalues:cases´)
        let association = Association {
            chain: 1,
            configuration: 2,
            place: 3,
        };
        let transaction = TransactionId::from_bytes([1; 32]);
        let reported = ReadNeed::<Fixture> {
            subject: ReadSubject::Transaction(transaction),
            association: &association,
        };
        let requested = ReadNeed {
            subject: ReadSubject::Transaction(transaction),
            association: &association,
        };
        let other = ReadNeed {
            subject: ReadSubject::Transaction(TransactionId::from_bytes([2; 32])),
            association: &association,
        };
        let bytes = [0xde, 0xad, 0x7f];
        let content = &bytes[..];
        let byte_answer = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Bytes(content),
        };
        assert!(byte_answer.corresponds_to(&requested));
        assert!(!byte_answer.corresponds_to(&other));
        match &byte_answer.observation {
            ReadObservation::Bytes(retained) => {
                assert_eq!(retained.as_ptr(), content.as_ptr());
                assert_eq!(retained.len(), content.len());
                assert_eq!(*retained, content);
            }
            _ => panic!("bytes changed outcome"),
        }
        let empty = &bytes[..0];
        let empty_answer = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Bytes(empty),
        };
        assert!(empty_answer.corresponds_to(&requested));
        assert!(!empty_answer.corresponds_to(&other));
        match &empty_answer.observation {
            ReadObservation::Bytes(retained) => {
                assert_eq!(retained.as_ptr(), empty.as_ptr());
                assert_eq!(retained.len(), 0);
            }
            _ => panic!("empty bytes changed outcome"),
        }

        let search = SearchContext(5);
        let not_found = ReadAnswer {
            need: &reported,
            observation: ReadObservation::NotFound { search: &search },
        };
        assert!(not_found.corresponds_to(&requested));
        assert!(!not_found.corresponds_to(&other));
        match &not_found.observation {
            ReadObservation::NotFound { search: retained } => {
                assert!(core::ptr::eq(*retained, &search));
                assert_eq!(retained.0, 5);
            }
            _ => panic!("not-found changed outcome"),
        }

        let refusal = Refusal(6);
        let refused = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Refused { cause: &refusal },
        };
        assert!(refused.corresponds_to(&requested));
        assert!(!refused.corresponds_to(&other));
        match &refused.observation {
            ReadObservation::Refused { cause } => {
                assert!(core::ptr::eq(*cause, &refusal));
                assert_eq!(cause.0, 6);
            }
            _ => panic!("refusal changed outcome"),
        }

        let obligation = AcquisitionObligation(7);
        let unavailable = ReadAnswer {
            need: &reported,
            observation: ReadObservation::Unavailable {
                obligation: &obligation,
            },
        };
        assert!(unavailable.corresponds_to(&requested));
        assert!(!unavailable.corresponds_to(&other));
        match &unavailable.observation {
            ReadObservation::Unavailable {
                obligation: retained,
            } => {
                assert!(core::ptr::eq(*retained, &obligation));
                assert_eq!(retained.0, 7);
            }
            _ => panic!("unavailability changed outcome"),
        }
    }
}
