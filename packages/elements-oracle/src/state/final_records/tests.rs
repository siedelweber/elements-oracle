use super::*;
use crate::border::{
    Coordinate, FinalPublication, FinalRecordChange, FinalRecordsRequest, GapValue, NativeOutpoint,
    PublicationFamily, PublicationValue, RecordRef, TokenValue, write_final_records,
};
use crate::predicates::AssumedFixtureBasis;
use crate::state::GrossMagnitude;
use elements_witness_types::{BlockHash, BurnTarget, NativeAsset, TransactionId};

fn basis() -> AssumedFixtureBasis<'static> {
    AssumedFixtureBasis::assume(BlockHash::from_bytes([7; 32]), &[])
}

fn gross(bytes: &[u8]) -> GrossMagnitude {
    GrossMagnitude::new(bytes)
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

fn outcome<B>(request: &FinalRecordsRequest<'_, B>) -> (FinalRecordsOutcome, Vec<u8>) {
    let mut destination = vec![0x5a; 4096];
    let answer = write_final_records(request, &mut destination);
    assert!(std::ptr::eq(answer.basis(), request.basis));
    if !matches!(answer.outcome(), FinalRecordsOutcome::Framed { .. }) {
        assert!(destination.iter().all(|byte| *byte == 0x5a));
    }
    (answer.outcome(), destination)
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
        included_totals: &[],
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
        target: &BurnTarget::from_bytes(*asset.as_bytes()),
        total: &nine,
    };
    let unchanged_gross = RecordRef::Gross {
        target: &BurnTarget::from_bytes(*asset.as_bytes()),
        total: &unchanged_nine,
    };
    let reverted_gross = RecordRef::Gross {
        target: &BurnTarget::from_bytes(*asset.as_bytes()),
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
    let (result, bytes) = outcome(&request(&fixture, &unchanged, &[], &[]));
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
    let (reverted, _) = outcome(&request(&fixture, &reverted_changes, &[], &[]));
    assert_eq!(reverted, result);

    for predecessor in [PriorRecord::Absent, PriorRecord::Present(tombstone)] {
        let changes = [FinalRecordChange {
            predecessor,
            final_value: tombstone,
        }];
        let (result, bytes) = outcome(&request(&fixture, &changes, &[], &[]));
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
    let (result, bytes) = outcome(&request(&fixture, &changes, &[], &[]));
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
    let (result, bytes) = outcome(&request(&fixture, &changes, &[], &[]));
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
        let (result, bytes) = outcome(&request(&fixture, &changes, &[], &[]));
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
    let (result, _) = outcome(&request(&fixture, &missing_before_closure, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(1),
            reason: FinalRecordsNeed::MissingPredecessor,
        }
    );

    let another_asset = NativeAsset::from_bytes([0; 32]);
    let two_missing = [
        FinalRecordChange {
            predecessor: PriorRecord::Missing,
            final_value: gross_row,
        },
        FinalRecordChange {
            predecessor: PriorRecord::Missing,
            final_value: RecordRef::Gross {
                target: &BurnTarget::from_bytes(*another_asset.as_bytes()),
                total: &nine,
            },
        },
    ];
    let (result, _) = outcome(&request(&fixture, &two_missing, &[], &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(1),
            reason: FinalRecordsNeed::MissingPredecessor,
        }
    );

    // (´verif:fnormcheck:delta´) Inclusion survives an unchanged zero cumulative value.
    let zero = gross(&[]);
    let zero_target = BurnTarget::from_bytes([6; 32]);
    let zero_gross = RecordRef::Gross {
        target: &zero_target,
        total: &zero,
    };
    let included = [RecordRef::IncludedTotal {
        target: &zero_target,
        total: &zero,
    }];
    let unchanged = [FinalRecordChange {
        predecessor: PriorRecord::Present(zero_gross),
        final_value: zero_gross,
    }];
    let supplied = FinalRecordsRequest {
        basis: &fixture,
        changes: &unchanged,
        included_totals: &included,
        catalogue: &[],
        publications: &[],
    };
    let (result, bytes) = outcome(&supplied);
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 1,
            written: 59
        }
    );
    assert_eq!(bytes[0], 6);
    let introduced = [FinalRecordChange {
        predecessor: PriorRecord::Absent,
        final_value: zero_gross,
    }];
    let supplied = FinalRecordsRequest {
        changes: &introduced,
        ..supplied
    };
    let (result, bytes) = outcome(&supplied);
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 2,
            written: 118
        }
    );
    assert_eq!((bytes[0], bytes[59]), (0, 6));
    let supplied = FinalRecordsRequest {
        included_totals: &[],
        ..supplied
    };
    let (result, bytes) = outcome(&supplied);
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 1,
            written: 59
        }
    );
    assert_eq!(bytes[0], 0);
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
    let (result, bytes) = outcome(&request(&fixture, &changes, &catalogue, &[]));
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

    // (´verif:fnormcheck:failure´) A later selected-list reservation fails
    // after a successful catalogue probe and leaves the caller's bytes alone.
    let mut sentinel = vec![0x5a; 4096];
    crate::storage::fail_after(Some(5));
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = write_final_records(&request(&fixture, &changes, &catalogue, &[]), &mut sentinel);
    }));
    crate::storage::fail_after(None);
    assert_eq!(
        failed.unwrap_err().downcast_ref::<&str>(),
        Some(&"unable to allocate more memory")
    );
    assert!(sentinel.iter().all(|byte| *byte == 0x5a));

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
    let (result, bytes) = outcome(&request(&fixture, &[], &catalogue, &publications));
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
    let (result, bytes) = outcome(&request(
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
    let (result, bytes) = outcome(&request(&fixture, &gap_only, &absent_window, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingWindow(identity),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let (result, bytes) = outcome(&request(&fixture, &changes, &absent_window, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingWindow(identity),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let absent_set = [catalogue[0], catalogue[1]];
    let (result, bytes) = outcome(&request(&fixture, &changes, &absent_set, &[]));
    assert_eq!(
        result,
        FinalRecordsOutcome::Need {
            location: FinalRecordLocation::Change(0),
            reason: FinalRecordsNeed::MissingKeySet(names[1]),
        }
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
}

/// ´test:unit:final-record-kind-and-target-order´
#[test]
fn final_record_kind_and_target_order() {
    // (´verif:fnormcheck:order´)
    let fixture = basis();
    // (´verif:fnormcheck:order´) Literal order is first, second; reversing
    // each key's bytes would reverse that relation.
    let mut first_bytes = [0; 32];
    first_bytes[0] = 1;
    first_bytes[31] = 200;
    let first = NativeAsset::from_bytes(first_bytes);
    let mut second_bytes = [0; 32];
    second_bytes[0] = 2;
    second_bytes[31] = 10;
    let second = NativeAsset::from_bytes(second_bytes);
    let nine = gross(&[9]);
    let ten = gross(&[10]);
    let changes = [
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                target: &BurnTarget::from_bytes(*second.as_bytes()),
                total: &ten,
            },
        },
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                target: &BurnTarget::from_bytes(*first.as_bytes()),
                total: &nine,
            },
        },
    ];
    let reversed = [changes[1], changes[0]];
    let (left, left_bytes) = outcome(&request(&fixture, &changes, &[], &[]));
    let (right, right_bytes) = outcome(&request(&fixture, &reversed, &[], &[]));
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

    // (´verif:fnormcheck:order´) Equal key bytes in different kinds remain
    // separate records, ranked Gross, Token, then the Token's Window.
    let same_key_changes = [
        changes[1],
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: token(&first, [4; 32]),
        },
    ];
    let same_key_catalogue = [RecordRef::Window {
        identity: &[4; 32],
        names: &[],
    }];
    let (result, bytes) = outcome(&request(
        &fixture,
        &same_key_changes,
        &same_key_catalogue,
        &[],
    ));
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 3,
            written: 419,
        }
    );
    assert_eq!(bytes[0], 0);
    assert_eq!(&bytes[9..41], first.as_bytes());
    assert_eq!(bytes[59], 1);
    assert_eq!(&bytes[68..100], first.as_bytes());
    assert_eq!(bytes[353], 3);
    assert!(bytes[419..].iter().all(|byte| *byte == 0x5a));
}

/// ´test:unit:final-record-order´
#[test]
fn final_record_order() {
    // (´verif:fnormcheck:order´)
    let fixture = basis();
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
    let (left, left_bytes) = outcome(&request(&fixture, &[], &[], &publications));
    let (right, right_bytes) = outcome(&request(&fixture, &[], &[], &swapped));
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
    let (left, left_bytes) = outcome(&request(&fixture, &[], &catalogue, &with_roots));
    let (right, right_bytes) = outcome(&request(
        &fixture,
        &[],
        &reversed_catalogue,
        &reversed_with_roots,
    ));
    assert_eq!(left, right);
    assert_eq!(left_bytes, right_bytes);
    assert!(matches!(left, FinalRecordsOutcome::Framed { count: 3, .. }));

    // (´verif:fnormcheck:order´) Shuffled included targets keep their literal
    // order beside token rows from two different native assets.
    let first_asset = NativeAsset::from_bytes([1; 32]);
    let second_asset = NativeAsset::from_bytes([2; 32]);
    let first_target = BurnTarget::from_bytes([1; 32]);
    let second_target = BurnTarget::from_bytes([2; 32]);
    let third_target = BurnTarget::from_bytes([3; 32]);
    let one = gross(&[1]);
    let two = gross(&[2]);
    let three = gross(&[3]);
    let token_changes = [
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: token(&second_asset, [4; 32]),
        },
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: token(&first_asset, [4; 32]),
        },
    ];
    let reversed_tokens = [token_changes[1], token_changes[0]];
    let included = [
        RecordRef::IncludedTotal {
            target: &third_target,
            total: &three,
        },
        RecordRef::IncludedTotal {
            target: &first_target,
            total: &one,
        },
        RecordRef::IncludedTotal {
            target: &second_target,
            total: &two,
        },
    ];
    let shuffled_included = [included[2], included[0], included[1]];
    let window = [RecordRef::Window {
        identity: &[4; 32],
        names: &[],
    }];
    let supplied = FinalRecordsRequest {
        basis: &fixture,
        changes: &token_changes,
        included_totals: &included,
        catalogue: &window,
        publications: &[],
    };
    let shuffled = FinalRecordsRequest {
        changes: &reversed_tokens,
        included_totals: &shuffled_included,
        ..supplied
    };
    let (left, left_bytes) = outcome(&supplied);
    let (right, right_bytes) = outcome(&shuffled);
    assert_eq!(left, right);
    assert_eq!(left_bytes, right_bytes);
    assert!(matches!(left, FinalRecordsOutcome::Framed { count: 6, .. }));
    assert_eq!(left_bytes[0], 1);
    assert_eq!(&left_bytes[9..41], first_asset.as_bytes());
    assert_eq!(left_bytes[294], 1);
    assert_eq!(&left_bytes[303..335], second_asset.as_bytes());
    assert_eq!(left_bytes[588], 3);
    assert_eq!(left_bytes[654], 6);
    assert_eq!(&left_bytes[663..695], first_target.as_bytes());
    assert_eq!(left_bytes[713], 6);
    assert_eq!(&left_bytes[722..754], second_target.as_bytes());
    assert_eq!(left_bytes[772], 6);
    assert_eq!(&left_bytes[781..813], third_target.as_bytes());
    assert!(left_bytes[831..].iter().all(|byte| *byte == 0x5a));
}

/// ´test:unit:final-record-failure´
#[test]
fn final_record_failure() {
    // (´verif:fnormcheck:failure´)
    let fixture = basis();
    let asset = NativeAsset::from_bytes([1; 32]);
    let other = NativeAsset::from_bytes([2; 32]);
    let nine = gross(&[9]);
    let zero = gross(&[0]);
    let row = RecordRef::Gross {
        target: &BurnTarget::from_bytes(*asset.as_bytes()),
        total: &nine,
    };
    let other_row = RecordRef::Gross {
        target: &BurnTarget::from_bytes(*other.as_bytes()),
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
    let (result, bytes) = outcome(&request(&fixture, &wrong, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::KeyMismatch
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));

    // (´verif:fnormcheck:failure´) Included rows form their own checked input phase.
    let included = RecordRef::IncludedTotal {
        target: &BurnTarget::from_bytes(*asset.as_bytes()),
        total: &zero,
    };
    let wrong_included = [row];
    let supplied = FinalRecordsRequest {
        basis: &fixture,
        changes: &[],
        included_totals: &wrong_included,
        catalogue: &[],
        publications: &[],
    };
    let (result, _) = outcome(&supplied);
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::IncludedTotal(0),
            FinalRecordsRefused::WrongRole
        )
    );
    let duplicate_included = [included, included];
    let supplied = FinalRecordsRequest {
        included_totals: &duplicate_included,
        ..supplied
    };
    let (result, _) = outcome(&supplied);
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::IncludedTotal(1),
            FinalRecordsRefused::DuplicateKey
        )
    );

    // (´verif:fnormcheck:failure´) The valid change reserves first; the
    // second reservation grows the included-total index after private progress.
    let included_only = [included];
    let supplied = FinalRecordsRequest {
        basis: &fixture,
        changes: &changes,
        included_totals: &included_only,
        catalogue: &[],
        publications: &[],
    };
    let mut sentinel = vec![0x5a; 4096];
    crate::storage::fail_after(Some(1));
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = write_final_records(&supplied, &mut sentinel);
    }));
    crate::storage::fail_after(None);
    assert_eq!(
        failed.unwrap_err().downcast_ref::<&str>(),
        Some(&"unable to allocate more memory")
    );
    assert!(sentinel.iter().all(|byte| *byte == 0x5a));

    let duplicate = [change, change];
    let (result, _) = outcome(&request(&fixture, &duplicate, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    // (´verif:fnormcheck:failure´) Earlier duplicate beats a later local failure.
    let duplicate_then_bad = [
        change,
        change,
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                target: &BurnTarget::from_bytes(*other.as_bytes()),
                total: &zero,
            },
        },
    ];
    let (result, _) = outcome(&request(&fixture, &duplicate_then_bad, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    // (´verif:fnormcheck:failure´) A zero value at a repeated key is valid, so the repeat refuses.
    let malformed_repeat = [
        change,
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: RecordRef::Gross {
                target: &BurnTarget::from_bytes(*asset.as_bytes()),
                total: &zero,
            },
        },
    ];
    let (result, _) = outcome(&request(&fixture, &malformed_repeat, &[], &[]));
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
    let (result, _) = outcome(&request(&fixture, &[], &duplicate_catalogue, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let catalogue_then_bad = [catalogue_row, catalogue_row, row];
    let (result, _) = outcome(&request(&fixture, &[], &catalogue_then_bad, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let reversed_names = [[2; 32], [1; 32]];
    let window = RecordRef::Window {
        identity: &[4; 32],
        names: &[],
    };
    let malformed_window_repeat = [
        window,
        RecordRef::Window {
            identity: &[4; 32],
            names: &reversed_names,
        },
    ];
    let (result, _) = outcome(&request(&fixture, &[], &malformed_window_repeat, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(1),
            FinalRecordsRefused::WindowOrder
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
    let (result, _) = outcome(&request(&fixture, &[], &[], &duplicate_publication));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let publication_then_bad = [
        pub_row,
        pub_row,
        FinalPublication {
            record: row,
            ..pub_row
        },
    ];
    let (result, _) = outcome(&request(&fixture, &[], &[], &publication_then_bad));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(1),
            FinalRecordsRefused::DuplicateKey
        )
    );
    let malformed_same_position = [
        pub_row,
        FinalPublication {
            record: RecordRef::Publication {
                position: 2,
                value: PublicationValue {
                    family: PublicationFamily::Origin,
                    predecessor: Some(&name),
                    name: &name,
                    established_length: 1,
                },
            },
            ..pub_row
        },
    ];
    let (result, _) = outcome(&request(&fixture, &[], &[], &malformed_same_position));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(1),
            FinalRecordsRefused::PublicationPredecessor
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
    let (result, _) = outcome(&request(&fixture, &wrong_role, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::WrongRole
        )
    );
    let bad_catalogue = [row];
    let (result, _) = outcome(&request(&fixture, &[], &bad_catalogue, &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Catalogue(0),
            FinalRecordsRefused::WrongRole
        )
    );
    // (´verif:fnormcheck:failure´) Changes precede included totals, which
    // precede the catalogue, even when both neighbouring phases would refuse.
    let supplied = FinalRecordsRequest {
        basis: &fixture,
        changes: &wrong,
        included_totals: &wrong_included,
        catalogue: &bad_catalogue,
        publications: &[],
    };
    let (result, bytes) = outcome(&supplied);
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::KeyMismatch
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let supplied = FinalRecordsRequest {
        changes: &[],
        ..supplied
    };
    let (result, bytes) = outcome(&supplied);
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::IncludedTotal(0),
            FinalRecordsRefused::WrongRole
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let bad_publication = [FinalPublication {
        record: row,
        required_windows: &[],
        required_key_sets: &[],
    }];
    let (result, _) = outcome(&request(&fixture, &[], &[], &bad_publication));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Publication(0),
            FinalRecordsRefused::WrongRole
        )
    );

    let RecordRef::Token { value, .. } = token(&asset, [0; 32]) else {
        unreachable!("token fixture")
    };
    let malformed_row = RecordRef::Token {
        asset: &asset,
        value: TokenValue {
            continuity: 0,
            ..value
        },
    };
    let malformed_last = [
        change,
        FinalRecordChange {
            predecessor: PriorRecord::Absent,
            final_value: malformed_row,
        },
    ];
    let (result, bytes) = outcome(&request(&fixture, &malformed_last, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(1),
            FinalRecordsRefused::Continuity
        )
    );
    assert!(bytes.iter().all(|byte| *byte == 0x5a));
    let bad_names = [[2; 32], [1; 32]];
    let malformed_window = [RecordRef::Window {
        identity: &[5; 32],
        names: &bad_names,
    }];
    let (result, _) = outcome(&request(&fixture, &[], &malformed_window, &[]));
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
    let (result, _) = outcome(&request(&fixture, &[], &malformed_keyset, &[]));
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
    let (result, _) = outcome(&request(&fixture, &[], &[], &malformed_publication));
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
    let (result, _) = outcome(&request(&fixture, &bad_predecessor, &[], &[]));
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
    let (result, _) = outcome(&request(&fixture, &bad_token, &[], &[]));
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
    let (result, _) = outcome(&request(&fixture, &bad_token, &[], &[]));
    assert_eq!(
        result,
        refused(
            FinalRecordLocation::Change(0),
            FinalRecordsRefused::GapPresence
        )
    );

    let request = request(&fixture, &changes, &[], &[]);
    for (before, reservation) in [
        (vec![0x5a; 60], 0),
        (vec![0x5a; 60], 4),
        (vec![0x5a; 60], 5),
        (vec![0x5a; 58], 6),
    ] {
        let mut unchanged = before.clone();
        crate::storage::fail_after(Some(reservation));
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = write_final_records(&request, &mut unchanged);
        }));
        crate::storage::fail_after(None);
        assert_eq!(
            failure.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(unchanged, before);
    }
    let overflow = std::panic::catch_unwind(|| {
        crate::storage::reserve_exact(&mut Vec::<u64>::new(), usize::MAX);
    });
    assert_eq!(
        overflow.unwrap_err().downcast_ref::<&str>(),
        Some(&"unable to allocate more memory")
    );
    for initial in [Vec::new(), vec![0x5a; 58], vec![0x5a; 59], vec![0x5a; 60]] {
        let old_len = initial.len();
        let mut destination = initial;
        let answer = write_final_records(&request, &mut destination);
        assert_eq!(
            answer.outcome(),
            FinalRecordsOutcome::Framed {
                count: 1,
                written: 59
            }
        );
        assert_eq!(destination.len(), old_len.max(59));
        if old_len > 59 {
            assert_eq!(destination[59], 0x5a);
        }
    }
}

/// ´test:unit:final-record-grounds´
#[test]
fn final_record_grounds() {
    // (´verif:fnormcheck:grounds´)
    let fixture = basis();
    let other = basis();
    let request = request(&fixture, &[], &[], &[]);
    let (result, _) = outcome(&request);
    assert_eq!(
        result,
        FinalRecordsOutcome::Framed {
            count: 0,
            written: 0
        }
    );
    let answer = answer(&fixture, result);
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
