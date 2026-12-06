use super::*;
use crate::border::{
    Coordinate, FinalPublication, FinalRecordChange, FinalRecordsRequest, GapValue, NativeOutpoint,
    PublicationFamily, PublicationValue, RecordRef, TokenValue, write_final_records,
};
use crate::predicates::AssumedFixtureBasis;
use crate::state::GrossMagnitude;
use elements_witness_types::{BlockHash, NativeAsset, TransactionId};

fn ceilings() -> LocalCeilings {
    LocalCeilings {
        input_bytes: u64::MAX,
        work_units: u64::MAX,
        temporary_bytes: u64::MAX,
        resident_bytes: u64::MAX,
        output_bytes: u64::MAX,
    }
}

fn basis() -> AssumedFixtureBasis<'static> {
    AssumedFixtureBasis::assume(BlockHash::from_bytes([7; 32]), &[])
}

fn gross(bytes: &[u8]) -> GrossMagnitude {
    GrossMagnitude::new(bytes, &mut LocalBudget::new(ceilings())).unwrap()
}

fn token<'a>(asset: &'a NativeAsset, window: [u8; 32]) -> RecordRef<'a> {
    RecordRef::Token {
        asset,
        value: TokenValue {
            origin: NativeOutpoint {
                transaction: TransactionId::from_bytes([1; 32]),
                index: 2,
            },
            frontier: NativeOutpoint {
                transaction: TransactionId::from_bytes([3; 32]),
                index: 4,
            },
            continuity: 1,
            current: Coordinate {
                endpoint: Some(TransactionId::from_bytes([1; 32])),
                window,
            },
            first_gap: None,
            last_gap: None,
        },
    }
}

fn gap<'a>(asset: &'a NativeAsset, handle: TransactionId, window: [u8; 32]) -> RecordRef<'a> {
    RecordRef::Gap {
        asset,
        handle,
        value: Some(GapValue {
            preceding: None,
            following: None,
            attached: Coordinate {
                endpoint: Some(TransactionId::from_bytes([1; 32])),
                window,
            },
        }),
    }
}

fn outcome<B>(request: &FinalRecordsRequest<'_, B>) -> (FinalRecordsOutcome, Vec<u8>, LocalUsage) {
    let mut destination = vec![0x5a; 4096];
    let answer = write_final_records(request, &mut destination, ceilings());
    assert!(std::ptr::eq(answer.basis(), request.basis));
    if !matches!(answer.outcome(), FinalRecordsOutcome::Framed { .. }) {
        assert!(destination.iter().all(|byte| *byte == 0x5a));
        assert_eq!(answer.usage().temporary_bytes, 0);
    }
    (answer.outcome(), destination, answer.usage())
}

fn request<'a, B>(
    basis: &'a B,
    changes: &'a [FinalRecordChange<'a>],
    catalogue: &'a [RecordRef<'a>],
    publications: &'a [FinalPublication<'a>],
) -> FinalRecordsRequest<'a, B> {
    FinalRecordsRequest {
        basis,
        changes,
        catalogue,
        publications,
    }
}

/// ´test:unit:final-record-delta´
#[test]
fn final_record_delta() {
    // (´verif:fnormcheck:delta´)
    let fixture = basis();
    let asset = NativeAsset::from_bytes([1; 32]);
    let handle = TransactionId::from_bytes([2; 32]);
    let nine = gross(&[0, 9]);
    let unchanged_nine = gross(&[0, 9]);
    let reverted_nine = gross(&[0, 9]);
    let gross_row = RecordRef::Gross {
        asset: &asset,
        total: &nine,
    };
    let unchanged_gross = RecordRef::Gross {
        asset: &asset,
        total: &unchanged_nine,
    };
    let reverted_gross = RecordRef::Gross {
        asset: &asset,
        total: &reverted_nine,
    };
    let token_row = token(&asset, [4; 32]);
    let present_gap = gap(&asset, handle, [4; 32]);
    let tombstone = RecordRef::Gap {
        asset: &asset,
        handle,
        value: None,
    };
    let unchanged = [
        FinalRecordChange {
            predecessor: PriorRecord::Present(unchanged_gross),
            final_value: gross_row,
        },
        FinalRecordChange {
            predecessor: PriorRecord::Present(token_row),
            final_value: token_row,
        },
        FinalRecordChange {
            predecessor: PriorRecord::Present(present_gap),
            final_value: present_gap,
        },
    ];
    let (result, bytes, _) = outcome(&request(&fixture, &unchanged, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 0,
            written: 0
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    // A reverted edit has equal contents in separate predecessor and final storage.
    let reverted_changes = [FinalRecordChange {
        predecessor: PriorRecord::Present(reverted_gross),
        final_value: gross_row,
    }];
    let (reverted, _, _) = outcome(&request(&fixture, &reverted_changes, &[], &[]));
    assert_eq!(reverted, result);

    for predecessor in [PriorRecord::Absent, PriorRecord::Present(tombstone)] {
        let changes = [FinalRecordChange {
            predecessor,
            final_value: tombstone,
        }];
        let (result, bytes, _) = outcome(&request(&fixture, &changes, &[], &[]));
        assert_eq!(
            result,
            FinalRecordsOutcome::Framed {
                count: 0,
                written: 0
            }
        );
        assert!(bytes.iter().all(|byte| *byte == 0x5a));
    }
    let changes = [FinalRecordChange {
        predecessor: PriorRecord::Present(present_gap),
        final_value: tombstone,
    }];
    let (result, bytes, _) = outcome(&request(&fixture, &changes, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 1,
            written: 82
        }
    );
    let mut expected = vec![2];
    expected.extend_from_slice(&64u64.to_be_bytes());
    expected.extend_from_slice(asset.as_bytes());
    expected.extend_from_slice(handle.as_bytes());
    expected.extend_from_slice(&1u64.to_be_bytes());
    expected.push(0);
    assert_eq!(&bytes[..82], expected.as_slice());
    assert!(bytes[82..].iter().all(|byte| *byte == 0x5a));

    let changes = [FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: gross_row,
    }];
    let (result, bytes, _) = outcome(&request(&fixture, &changes, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 1,
            written: 59
        }
    );
    let mut expected = vec![0];
    expected.extend_from_slice(&32u64.to_be_bytes());
    expected.extend_from_slice(asset.as_bytes());
    expected.extend_from_slice(&10u64.to_be_bytes());
    expected.extend_from_slice(&[1]);
    expected.extend_from_slice(&1u64.to_be_bytes());
    expected.push(9);
    assert_eq!(&bytes[..59], expected.as_slice());

    for final_value in [gross_row, tombstone] {
        let changes = [FinalRecordChange {
            predecessor: PriorRecord::Missing,
            final_value,
        }];
        let (result, bytes, _) = outcome(&request(&fixture, &changes, &[], &[]));
        assert_eq!(
            result,
            FinalRecordsOutcome::Need {
                location: FinalRecordLocation::Change(0),
                reason: FinalRecordsNeed::MissingPredecessor,
            }
        );
        assert!(bytes.iter().all(|byte| *byte == 0x5a));
    }
    let missing_before_closure = [
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: token_row,
        },
        FinalRecordChange {
            predecessor: PriorRecord::Missing,
            final_value: present_gap,
        },
    ];
    let (result, _, _) = outcome(&request(&fixture, &missing_before_closure, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(1),
            reason: FinalRecordsNeed::MissingPredecessor,
        }
    );
}

/// ´test:unit:final-record-associations´
#[test]
fn final_record_associations() {
    // (´verif:fnormcheck:associations´)
    let claims = ["objects already stored"];
    let fixture = AssumedFixtureBasis::assume(BlockHash::from_bytes([7; 32]), &claims);
    let asset = NativeAsset::from_bytes([1; 32]);
    let handle = TransactionId::from_bytes([2; 32]);
    let identity = [3; 32];
    let extra_identity = [8; 32];
    let names = [[4; 32], [5; 32]];
    let unused_name = [9; 32];
    let publication_name = [6; 32];
    let changes = [
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: token(&asset, identity),
        },
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: gap(&asset, handle, identity),
        },
    ];
    let catalogue = [
        RecordRef::Window {
            identity: &identity,
            names: &names,
        },
        RecordRef::KeySet {
            name: &names[0],
            established_length: 1,
        },
        RecordRef::KeySet {
            name: &names[1],
            established_length: 2,
        },
        RecordRef::Window {
            identity: &extra_identity,
            names: &[],
        },
        RecordRef::KeySet {
            name: &unused_name,
            established_length: 3,
        },
    ];
    let (result, bytes, _) = outcome(&request(&fixture, &changes, &catalogue, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 5,
            written: 793
        }
    );
    assert_eq!(bytes[0], 1);
    assert_eq!(bytes[294], 2);
    assert_eq!(bytes[515], 3);
    assert_eq!(&bytes[524..556], &identity);
    assert_eq!(bytes[661], 4);
    assert_eq!(&bytes[670..702], &names[0]);
    assert_eq!(bytes[727], 4);
    assert_eq!(&bytes[736..768], &names[1]);
    assert!(bytes[793..].iter().all(|byte| *byte == 0x5a));

    let roots = [extra_identity];
    let publications = [FinalPublication {
        record: RecordRef::Publication {
            position: 11,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: None,
                name: &publication_name,
                established_length: 7,
            },
        },
        required_windows: &roots,
        required_key_sets: &[],
    }];
    let (result, bytes, _) = outcome(&request(&fixture, &[], &catalogue, &publications));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 2,
            written: 182
        }
    );
    assert_eq!(bytes[0], 3);
    assert_eq!(&bytes[9..41], &extra_identity);
    assert_eq!(bytes[66], 5);
    assert!(bytes[182..].iter().all(|byte| *byte == 0x5a));

    let direct_names = [unused_name];
    let direct_publication = [FinalPublication {
        record: publications[0].record,
        required_windows: &[],
        required_key_sets: &direct_names,
    }];
    let (result, bytes, _) = outcome(&request(
        &fixture,
        &[],
        &[catalogue[4]],
        &direct_publication,
    ));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 2,
            written: 182
        }
    );
    assert_eq!(bytes[0], 4);
    assert_eq!(&bytes[9..41], &unused_name);
    assert_eq!(bytes[66], 5);
    assert!(bytes[182..].iter().all(|byte| *byte == 0x5a));

    let absent_window = [catalogue[1], catalogue[2]];
    let gap_only = [changes[1]];
    let (result, bytes, _) = outcome(&request(&fixture, &gap_only, &absent_window, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingWindow(identity),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let (result, bytes, _) = outcome(&request(&fixture, &changes, &absent_window, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingWindow(identity),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let absent_set = [catalogue[0], catalogue[1]];
    let (result, bytes, _) = outcome(&request(&fixture, &changes, &absent_set, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingKeySet(names[1]),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
}

/// ´test:unit:final-record-order´
#[test]
fn final_record_order() {
    // (´verif:fnormcheck:order´)
    let fixture = basis();
    let first = NativeAsset::from_bytes(core::array::from_fn(|i| i as u8));
    let second = NativeAsset::from_bytes(core::array::from_fn(|i| 255 - i as u8));
    let nine = gross(&[9]);
    let ten = gross(&[10]);
    let changes = [
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                asset: &second,
                total: &ten,
            },
        },
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                asset: &first,
                total: &nine,
            },
        },
    ];
    let reversed = [changes[1], changes[0]];
    let (left, left_bytes, _) = outcome(&request(&fixture, &changes, &[], &[]));
    let (right, right_bytes, _) = outcome(&request(&fixture, &reversed, &[], &[]));
    assert_eq!(
        left,
        FinalRecordsOutcome::Framed {
            count: 2,
            written: 118
        }
    );
    assert_eq!(right, left);
    assert_eq!(left_bytes, right_bytes);
    assert_eq!(left_bytes[0], 0);
    assert_eq!(&left_bytes[9..41], first.as_bytes());
    assert_eq!(left_bytes[59], 0);
    assert_eq!(&left_bytes[68..100], second.as_bytes());
    assert!(left_bytes[118..].iter().all(|byte| *byte == 0x5a));

    let name = [6; 32];
    let p2 = FinalPublication {
        record: RecordRef::Publication {
            position: 2,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: None,
                name: &name,
                established_length: 1,
            },
        },
        required_windows: &[],
        required_key_sets: &[],
    };
    let p10 = FinalPublication {
        record: RecordRef::Publication {
            position: 10,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: None,
                name: &name,
                established_length: 1,
            },
        },
        required_windows: &[],
        required_key_sets: &[],
    };
    let publications = [p10, p2];
    let swapped = [p2, p10];
    let (left, left_bytes, _) = outcome(&request(&fixture, &[], &[], &publications));
    let (right, right_bytes, _) = outcome(&request(&fixture, &[], &[], &swapped));
    assert_eq!(
        left,
        FinalRecordsOutcome::Framed {
            count: 2,
            written: 232
        }
    );
    assert_eq!(right, left);
    assert_eq!(left_bytes, right_bytes);
    assert_eq!(left_bytes[0], 5);
    assert_eq!(&left_bytes[9..17], &2u64.to_be_bytes());
    assert_eq!(left_bytes[116], 5);
    assert_eq!(&left_bytes[125..133], &10u64.to_be_bytes());

    let window_a = [3; 32];
    let window_b = [4; 32];
    let catalogue = [
        RecordRef::Window {
            identity: &window_b,
            names: &[],
        },
        RecordRef::Window {
            identity: &window_a,
            names: &[],
        },
    ];
    let reversed_catalogue = [catalogue[1], catalogue[0]];
    let roots = [window_b, window_a];
    let reversed_roots = [window_a, window_b];
    let with_roots = [FinalPublication {
        required_windows: &roots,
        ..p2
    }];
    let reversed_with_roots = [FinalPublication {
        required_windows: &reversed_roots,
        ..p2
    }];
    let (left, left_bytes, _) = outcome(&request(&fixture, &[], &catalogue, &with_roots));
    let (right, right_bytes, _) = outcome(&request(
        &fixture,
        &[],
        &reversed_catalogue,
        &reversed_with_roots,
    ));
    assert_eq!(left, right);
    assert_eq!(left_bytes, right_bytes);
    assert!(matches!(left, FinalRecordsOutcome::Framed { count: 3, .. }));
}

/// ´test:unit:final-record-failure´
#[test]
fn final_record_failure() {
    // (´verif:fnormcheck:failure´)
    let fixture = basis();
    let asset = NativeAsset::from_bytes([1; 32]);
    let other = NativeAsset::from_bytes([2; 32]);
    let nine = gross(&[9]);
    let row = RecordRef::Gross {
        asset: &asset,
        total: &nine,
    };
    let other_row = RecordRef::Gross {
        asset: &other,
        total: &nine,
    };
    let change = FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: row,
    };
    let changes = [change];
    let wrong = [FinalRecordChange {
        predecessor: PriorRecord::Present(other_row),
        final_value: row,
    }];
    let (result, bytes, _) = outcome(&request(&fixture, &wrong, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::KeyMismatch
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));

    let duplicate = [change, change];
    let (result, _, _) = outcome(&request(&fixture, &duplicate, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let name = [4; 32];
    let catalogue_row = RecordRef::KeySet {
        name: &name,
        established_length: 1,
    };
    let duplicate_catalogue = [catalogue_row, catalogue_row];
    let (result, _, _) = outcome(&request(&fixture, &[], &duplicate_catalogue, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let pub_row = FinalPublication {
        record: RecordRef::Publication {
            position: 2,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: None,
                name: &name,
                established_length: 1,
            },
        },
        required_windows: &[],
        required_key_sets: &[],
    };
    let duplicate_publication = [pub_row, pub_row];
    let (result, _, _) = outcome(&request(&fixture, &[], &[], &duplicate_publication));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let wrong_names = [[2; 32], [1; 32]];
    let wrong_role = [FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: RecordRef::Window {
            identity: &[4; 32],
            names: &wrong_names,
        },
    }];
    let (result, _, _) = outcome(&request(&fixture, &wrong_role, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::WrongRole
        )
    );
    let bad_catalogue = [row];
    let (result, _, _) = outcome(&request(&fixture, &[], &bad_catalogue, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(0),
            FinalRecordsRefused::WrongRole
        )
    );
    let bad_publication = [FinalPublication {
        record: row,
        required_windows: &[],
        required_key_sets: &[],
    }];
    let (result, _, _) = outcome(&request(&fixture, &[], &[], &bad_publication));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(0),
            FinalRecordsRefused::WrongRole
        )
    );

    let zero = gross(&[0]);
    let zero_row = RecordRef::Gross {
        asset: &asset,
        total: &zero,
    };
    let malformed_last = [
        change,
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: zero_row,
        },
    ];
    let (result, bytes, _) = outcome(&request(&fixture, &malformed_last, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(1),
            FinalRecordsRefused::ZeroGross
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let bad_names = [[2; 32], [1; 32]];
    let malformed_window = [RecordRef::Window {
        identity: &[5; 32],
        names: &bad_names,
    }];
    let (result, _, _) = outcome(&request(&fixture, &[], &malformed_window, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(0),
            FinalRecordsRefused::WindowOrder
        )
    );
    let short_name = [1; 31];
    let malformed_keyset = [RecordRef::KeySet {
        name: &short_name,
        established_length: 1,
    }];
    let (result, _, _) = outcome(&request(&fixture, &[], &malformed_keyset, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(0),
            FinalRecordsRefused::NameWidth
        )
    );
    let malformed_publication = [FinalPublication {
        record: RecordRef::Publication {
            position: 1,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: Some(&name),
                name: &name,
                established_length: 1,
            },
        },
        required_windows: &[],
        required_key_sets: &[],
    }];
    let (result, _, _) = outcome(&request(&fixture, &[], &[], &malformed_publication));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(0),
            FinalRecordsRefused::PublicationPredecessor
        )
    );
    let mut invalid_token = token(&asset, [3; 32]);
    if let RecordRef::Token { value, .. } = &mut invalid_token {
        value.continuity = 0;
    }
    let bad_predecessor = [FinalRecordChange {
        predecessor: PriorRecord::Present(invalid_token),
        final_value: token(&asset, [3; 32]),
    }];
    let (result, _, _) = outcome(&request(&fixture, &bad_predecessor, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::Continuity
        )
    );
    let bad_token = [FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: invalid_token,
    }];
    let (result, _, _) = outcome(&request(&fixture, &bad_token, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::Continuity
        )
    );
    let mut one_gap = token(&asset, [3; 32]);
    if let RecordRef::Token { value, .. } = &mut one_gap {
        value.first_gap = Some(TransactionId::from_bytes([6; 32]));
    }
    let bad_token = [FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: one_gap,
    }];
    let (result, _, _) = outcome(&request(&fixture, &bad_token, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::GapPresence
        )
    );

    let request = request(&fixture, &changes, &[], &[]);
    let mut short = [0x5a; 58];
    let answer = write_final_records(&request, &mut short, ceilings());
    assert_eq!(
        answer.outcome(),
        FinalRecordsOutcome::Unable(FinalRecordsUnable::OutputCapacity { required: 59 })
    );
    assert_eq!(short, [0x5a; 58]);
    assert_eq!(answer.usage().temporary_bytes, 0);

    let (success, _, usage) = outcome(&request);
    assert!(matches!(success, FinalRecordsOutcome::Framed { .. }));
    for (dimension, tighten) in [
        (
            Dimension::InputBytes,
            LocalCeilings {
                input_bytes: usage.input_bytes - 1,
                ..ceilings()
            },
        ),
        (
            Dimension::WorkUnits,
            LocalCeilings {
                work_units: usage.work_units - 1,
                ..ceilings()
            },
        ),
        (
            Dimension::TemporaryBytes,
            LocalCeilings {
                temporary_bytes: usage.temporary_high_water - 1,
                ..ceilings()
            },
        ),
        (
            Dimension::OutputBytes,
            LocalCeilings {
                output_bytes: usage.output_bytes - 1,
                ..ceilings()
            },
        ),
    ] {
        let mut destination = [0x5a; 128];
        let answer = write_final_records(&request, &mut destination, tighten);
        assert_eq!(
            answer.outcome(),
            FinalRecordsOutcome::Unable(FinalRecordsUnable::Exhausted(dimension))
        );
        assert_eq!(destination, [0x5a; 128]);
        assert_eq!(answer.usage().temporary_bytes, 0);
    }
}

/// ´test:unit:final-record-grounds´
#[test]
fn final_record_grounds() {
    // (´verif:fnormcheck:grounds´)
    let fixture = basis();
    let other = basis();
    let request = request(&fixture, &[], &[], &[]);
    let (result, _, _) = outcome(&request);
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 0,
            written: 0
        }
    );
    let answer = answer(&fixture, LocalUsage::default(), result);
    assert!(same_basis(&answer, &fixture));
    assert!(!same_basis(&answer, &other));
    let key = records::key(RecordRef::KeySet {
        name: &[1; 32],
        established_length: 0,
    })
    .unwrap();
    assert!(stream_step(None, key, 0, 1));
    assert!(!stream_step(Some(key), key, 1, 2));
    assert!(!stream_step(None, key, 1, 1));
    if cfg!(debug_assertions) {
        assert!(std::panic::catch_unwind(|| assert_basis_ground(&answer, &other)).is_err());
        assert!(
            std::panic::catch_unwind(|| assert_stream_step(stream_step(Some(key), key, 1, 2)))
                .is_err()
        );
        assert!(
            std::panic::catch_unwind(|| assert_stream_step(stream_step(None, key, 1, 1))).is_err()
        );
    }
}
