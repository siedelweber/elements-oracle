//! Private framing of supplied final logical records (´def:fframe:scope´).

use elements_witness_types::{BurnTarget, NativeAsset, TransactionId};

use crate::state::GrossMagnitude;

/// A raw transaction and its output index (´def:fnormvalues:records´).
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct NativeOutpoint {
    pub transaction: TransactionId,
    pub index: u64,
}

/// An optional endpoint and its supplied window identity (´def:fnormvalues:records´).
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Coordinate {
    pub endpoint: Option<TransactionId>,
    pub window: [u8; 32],
}

/// Supplied supported-prefix fields for a Token record (´def:fnormvalues:records´).
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct TokenValue {
    pub origin: NativeOutpoint,
    pub frontier: NativeOutpoint,
    pub continuity: u8,
    pub current: Coordinate,
    pub first_gap: Option<TransactionId>,
    pub last_gap: Option<TransactionId>,
}

/// Supplied links and attached coordinate for a present Gap (´def:fnormvalues:records´).
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct GapValue {
    pub preceding: Option<TransactionId>,
    pub following: Option<TransactionId>,
    pub attached: Coordinate,
}

/// The two publication families in the record catalogue (´tab:ostate:records´).
#[derive(Clone, Copy)]
pub enum PublicationFamily {
    Origin,
    Entry,
}

/// Supplied publication identity and length fields (´def:fnormvalues:records´).
#[derive(Clone, Copy)]
pub struct PublicationValue<'a> {
    pub family: PublicationFamily,
    pub predecessor: Option<&'a [u8]>,
    pub name: &'a [u8],
    pub established_length: u64,
}

/// Borrowed record values in the canonical catalogue (´def:fframe:records´).
#[derive(Clone, Copy)]
pub enum RecordRef<'a> {
    Gross {
        target: &'a BurnTarget,
        total: &'a GrossMagnitude,
    },
    IncludedTotal {
        target: &'a BurnTarget,
        total: &'a GrossMagnitude,
    },
    Token {
        asset: &'a NativeAsset,
        value: TokenValue,
    },
    Gap {
        asset: &'a NativeAsset,
        handle: TransactionId,
        value: Option<GapValue>,
    },
    Window {
        identity: &'a [u8; 32],
        names: &'a [[u8; 32]],
    },
    KeySet {
        name: &'a [u8],
        established_length: u64,
    },
    Publication {
        position: u64,
        value: PublicationValue<'a>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameRefused {
    Continuity,
    GapPresence,
    WindowOrder,
    NameWidth,
    PublicationPredecessor,
    RecordOrder,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameUnable {
    Length,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameError {
    Refused(FrameRefused),
    Unable(FrameUnable),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FrameSize {
    pub count: u64,
    pub bytes: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FrameResult {
    pub count: u64,
    pub written: usize,
}

fn same_measure(result: FrameResult, measured: FrameSize) -> bool {
    result.count == measured.count && result.written == measured.bytes
}

fn completed(measured: FrameSize, written: usize) -> FrameResult {
    let result = FrameResult {
        count: measured.count,
        written,
    };
    // (´inv:oraclestore:same-records´)
    debug_assert!(same_measure(result, measured));
    result
}

fn sum(a: usize, b: usize) -> Result<usize, FrameError> {
    // (´alg:fframe:scalars´) Recipe length is checked in U before allocation capacity.
    let a = u64::try_from(a).map_err(|_| FrameError::Unable(FrameUnable::Length))?;
    let b = u64::try_from(b).map_err(|_| FrameError::Unable(FrameUnable::Length))?;
    let value = a
        .checked_add(b)
        .ok_or(FrameError::Unable(FrameUnable::Length))?;
    let Ok(value) = usize::try_from(value) else {
        panic!("unable to allocate more memory");
    };
    Ok(value)
}

fn b_size(len: usize) -> Result<usize, FrameError> {
    sum(8, len)
}

fn l_size(fields: &[usize]) -> Result<usize, FrameError> {
    u64::try_from(fields.len()).map_err(|_| FrameError::Unable(FrameUnable::Length))?;
    fields
        .iter()
        .try_fold(8, |size, field| sum(size, b_size(*field)?))
}

fn optional_size(present: bool, len: usize) -> Result<usize, FrameError> {
    if present { sum(1, b_size(len)?) } else { Ok(1) }
}

fn coordinate_size(value: Coordinate) -> Result<usize, FrameError> {
    l_size(&[optional_size(value.endpoint.is_some(), 32)?, 32])
}

fn body_size(record: RecordRef<'_>) -> Result<usize, FrameError> {
    match record {
        RecordRef::Gross { total, .. } | RecordRef::IncludedTotal { total, .. } => {
            Ok(total.as_bytes().len())
        }
        RecordRef::Token { value, .. } => l_size(&[
            40,
            40,
            1,
            coordinate_size(value.current)?,
            optional_size(value.first_gap.is_some(), 32)?,
            optional_size(value.last_gap.is_some(), 32)?,
        ]),
        RecordRef::Gap {
            value: Some(value), ..
        } => l_size(&[
            optional_size(value.preceding.is_some(), 32)?,
            optional_size(value.following.is_some(), 32)?,
            coordinate_size(value.attached)?,
        ]),
        RecordRef::Gap { value: None, .. } => Ok(0),
        RecordRef::Window { names, .. } => {
            // (´alg:fframe:scalars´) Include the list header in the U length.
            let items = u64::try_from(names.len())
                .map_err(|_| FrameError::Unable(FrameUnable::Length))?
                .checked_mul(40)
                .and_then(|bytes| bytes.checked_add(8))
                .ok_or(FrameError::Unable(FrameUnable::Length))?;
            let Ok(items) = usize::try_from(items) else {
                panic!("unable to allocate more memory");
            };
            Ok(items)
        }
        RecordRef::KeySet { .. } => Ok(8),
        RecordRef::Publication { value, .. } => {
            l_size(&[1, optional_size(value.predecessor.is_some(), 32)?, 32, 8])
        }
    }
}

fn value_size(record: RecordRef<'_>) -> Result<usize, FrameError> {
    match record {
        RecordRef::Gap { value: None, .. } => Ok(1),
        _ => sum(1, b_size(body_size(record)?)?),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Key {
    pub(crate) kind: u8,
    pub(crate) bytes: [u8; 64],
    pub(crate) len: usize,
}

impl Key {
    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

pub(crate) fn key(record: RecordRef<'_>) -> Result<Key, FrameError> {
    let mut bytes = [0; 64];
    let (kind, len) = match record {
        RecordRef::Gross { target, .. } => {
            bytes[..32].copy_from_slice(target.as_bytes());
            (0, 32)
        }
        RecordRef::Token { asset, .. } => {
            bytes[..32].copy_from_slice(asset.as_bytes());
            (1, 32)
        }
        RecordRef::Gap { asset, handle, .. } => {
            bytes[..32].copy_from_slice(asset.as_bytes());
            bytes[32..].copy_from_slice(handle.as_bytes());
            (2, 64)
        }
        RecordRef::Window { identity, .. } => {
            bytes[..32].copy_from_slice(identity);
            (3, 32)
        }
        RecordRef::KeySet { name, .. } => {
            if name.len() != 32 {
                return Err(FrameError::Refused(FrameRefused::NameWidth));
            }
            bytes[..32].copy_from_slice(name);
            (4, 32)
        }
        RecordRef::Publication { position, .. } => {
            bytes[..8].copy_from_slice(&position.to_be_bytes());
            (5, 8)
        }
        RecordRef::IncludedTotal { target, .. } => {
            bytes[..32].copy_from_slice(target.as_bytes());
            (6, 32)
        }
    };
    Ok(Key { kind, bytes, len })
}

pub(crate) fn validate(record: RecordRef<'_>) -> Result<(), FrameError> {
    match record {
        RecordRef::Token { value, .. } => {
            if value.continuity != 1 {
                return Err(FrameError::Refused(FrameRefused::Continuity));
            }
            if value.first_gap.is_some() != value.last_gap.is_some() {
                return Err(FrameError::Refused(FrameRefused::GapPresence));
            }
        }
        RecordRef::Window { names, .. } => {
            if names.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(FrameError::Refused(FrameRefused::WindowOrder));
            }
        }
        RecordRef::Publication { value, .. } => {
            if value.name.len() != 32 || value.predecessor.is_some_and(|p| p.len() != 32) {
                return Err(FrameError::Refused(FrameRefused::NameWidth));
            }
            if matches!(value.family, PublicationFamily::Origin) == value.predecessor.is_some() {
                return Err(FrameError::Refused(FrameRefused::PublicationPredecessor));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Validate the entire stream and measure it without allocating (´sig:fframe:write´).
pub(crate) fn measure(records: &[RecordRef<'_>]) -> Result<FrameSize, FrameError> {
    let count =
        u64::try_from(records.len()).map_err(|_| FrameError::Unable(FrameUnable::Length))?;
    let mut bytes = 0usize;
    let mut previous: Option<Key> = None;
    for record in records {
        let current = key(*record)?;
        let value = value_size(*record)?;
        validate(*record)?;
        if let Some(last) = previous
            && (current.kind, current.as_bytes()) <= (last.kind, last.as_bytes())
        {
            return Err(FrameError::Refused(FrameRefused::RecordOrder));
        }
        bytes = sum(bytes, sum(1, sum(b_size(current.len)?, b_size(value)?)?)?)?;
        previous = Some(current);
    }
    Ok(FrameSize { count, bytes })
}

struct Writer<'a> {
    bytes: &'a mut [u8],
    at: usize,
}

impl Writer<'_> {
    fn raw(&mut self, value: &[u8]) {
        let end = self.at + value.len();
        self.bytes[self.at..end].copy_from_slice(value);
        self.at = end;
    }

    fn u(&mut self, value: usize) {
        self.raw(&(value as u64).to_be_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.raw(&value.to_be_bytes());
    }

    fn b(&mut self, value: &[u8]) {
        self.u(value.len());
        self.raw(value);
    }

    fn optional(&mut self, value: Option<&[u8]>) {
        if let Some(value) = value {
            self.raw(&[1]);
            self.b(value);
        } else {
            self.raw(&[0]);
        }
    }

    fn coordinate(&mut self, value: Coordinate) {
        self.u(2);
        self.u(if value.endpoint.is_some() { 41 } else { 1 });
        self.optional(
            value
                .endpoint
                .as_ref()
                .map(TransactionId::as_bytes)
                .map(<[u8; 32]>::as_slice),
        );
        self.u(32);
        self.raw(&value.window);
    }

    fn outpoint(&mut self, value: NativeOutpoint) {
        self.raw(value.transaction.as_bytes());
        self.u64(value.index);
    }

    fn body(&mut self, record: RecordRef<'_>) {
        match record {
            RecordRef::Gross { total, .. } | RecordRef::IncludedTotal { total, .. } => {
                self.raw(total.as_bytes())
            }
            RecordRef::Token { value, .. } => {
                self.u(6);
                self.u(40);
                self.outpoint(value.origin);
                self.u(40);
                self.outpoint(value.frontier);
                self.u(1);
                self.raw(&[value.continuity]);
                self.u(coordinate_size(value.current).expect("measured coordinate"));
                self.coordinate(value.current);
                self.u(optional_size(value.first_gap.is_some(), 32).expect("measured optional"));
                self.optional(
                    value
                        .first_gap
                        .as_ref()
                        .map(TransactionId::as_bytes)
                        .map(<[u8; 32]>::as_slice),
                );
                self.u(optional_size(value.last_gap.is_some(), 32).expect("measured optional"));
                self.optional(
                    value
                        .last_gap
                        .as_ref()
                        .map(TransactionId::as_bytes)
                        .map(<[u8; 32]>::as_slice),
                );
            }
            RecordRef::Gap {
                value: Some(value), ..
            } => {
                self.u(3);
                self.u(optional_size(value.preceding.is_some(), 32).expect("measured optional"));
                self.optional(
                    value
                        .preceding
                        .as_ref()
                        .map(TransactionId::as_bytes)
                        .map(<[u8; 32]>::as_slice),
                );
                self.u(optional_size(value.following.is_some(), 32).expect("measured optional"));
                self.optional(
                    value
                        .following
                        .as_ref()
                        .map(TransactionId::as_bytes)
                        .map(<[u8; 32]>::as_slice),
                );
                self.u(coordinate_size(value.attached).expect("measured coordinate"));
                self.coordinate(value.attached);
            }
            RecordRef::Gap { value: None, .. } => unreachable!("tombstone has no body"),
            RecordRef::Window { names, .. } => {
                self.u(names.len());
                for name in names {
                    self.b(name);
                }
            }
            RecordRef::KeySet {
                established_length, ..
            } => self.u64(established_length),
            RecordRef::Publication { value, .. } => {
                self.u(4);
                self.u(1);
                self.raw(&[match value.family {
                    PublicationFamily::Origin => 0,
                    PublicationFamily::Entry => 1,
                }]);
                self.u(optional_size(value.predecessor.is_some(), 32).expect("measured optional"));
                self.optional(value.predecessor);
                self.u(32);
                self.raw(value.name);
                self.u(8);
                self.u64(value.established_length);
            }
        }
    }

    fn frame(&mut self, record: RecordRef<'_>) {
        let key = key(record).expect("measured key");
        let value = value_size(record).expect("measured value");
        self.raw(&[key.kind]);
        self.b(key.as_bytes());
        self.u(value);
        if matches!(record, RecordRef::Gap { value: None, .. }) {
            self.raw(&[0]);
        } else {
            self.raw(&[1]);
            self.u(body_size(record).expect("measured body"));
            self.body(record);
        }
    }
}

/// All fallible checks precede the first output mutation (´sig:fframe:write´).
pub(crate) fn write(
    records: &[RecordRef<'_>],
    destination: &mut [u8],
) -> Result<FrameResult, FrameError> {
    let measured = measure(records)?;
    // The public caller establishes this extent before dispatch (´sig:fframe:write´).
    assert!(destination.len() >= measured.bytes);
    let mut writer = Writer {
        bytes: destination,
        at: 0,
    };
    for record in records {
        writer.frame(*record);
    }
    Ok(completed(measured, writer.at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::AssumedFixtureBasis;
    use crate::state::final_records::{
        FinalPublication, FinalRecordChange, FinalRecordsOutcome, FinalRecordsRequest, PriorRecord,
        write_final_records,
    };
    use elements_witness_types::BlockHash;

    fn bytes(records: &[RecordRef<'_>]) -> Vec<u8> {
        // (´verif:fframe:bytes´) Supply association rows to the public normalizer.
        let mut changes = Vec::new();
        let mut included_totals = Vec::new();
        let mut catalogue = Vec::new();
        let mut publications = Vec::new();
        let mut window_ids = Vec::new();
        let mut explicit_window_ids = Vec::new();
        let mut key_names = Vec::new();
        let mut explicit_key_names = Vec::new();
        for record in records {
            match *record {
                RecordRef::IncludedTotal { .. } => included_totals.push(*record),
                RecordRef::Gross { .. } | RecordRef::Token { .. } | RecordRef::Gap { .. } => {
                    let predecessor = if let RecordRef::Gap {
                        asset,
                        handle,
                        value: None,
                    } = *record
                    {
                        PriorRecord::Present(RecordRef::Gap {
                            asset,
                            handle,
                            value: Some(GapValue {
                                preceding: None,
                                following: None,
                                attached: Coordinate {
                                    endpoint: None,
                                    window: [0; 32],
                                },
                            }),
                        })
                    } else {
                        PriorRecord::Absent
                    };
                    changes.push(FinalRecordChange {
                        predecessor,
                        final_value: *record,
                    });
                    match *record {
                        RecordRef::Token { value, .. } => window_ids.push(value.current.window),
                        RecordRef::Gap {
                            value: Some(value), ..
                        } => {
                            window_ids.push(value.attached.window);
                        }
                        _ => {}
                    }
                }
                RecordRef::Window { identity, names } => {
                    catalogue.push(*record);
                    explicit_window_ids.push(*identity);
                    for name in names {
                        key_names.push(name);
                    }
                }
                RecordRef::KeySet { name, .. } => {
                    catalogue.push(*record);
                    explicit_key_names.push(name.try_into().expect("fixed name"));
                }
                RecordRef::Publication { .. } => publications.push(FinalPublication {
                    record: *record,
                    required_windows: &[],
                    required_key_sets: &[],
                }),
            }
        }
        for identity in &window_ids {
            if !explicit_window_ids.contains(identity) {
                catalogue.push(RecordRef::Window {
                    identity,
                    names: &[],
                });
            }
        }
        for name in &key_names {
            if !explicit_key_names.contains(*name) {
                catalogue.push(RecordRef::KeySet {
                    name: *name,
                    established_length: 0,
                });
            }
        }
        let dummy_name = [9; 32];
        if !explicit_window_ids.is_empty() || !explicit_key_names.is_empty() {
            publications.push(FinalPublication {
                record: RecordRef::Publication {
                    position: u64::MAX,
                    value: PublicationValue {
                        family: PublicationFamily::Origin,
                        predecessor: None,
                        name: &dummy_name,
                        established_length: 0,
                    },
                },
                required_windows: &explicit_window_ids,
                required_key_sets: &explicit_key_names,
            });
        }
        let claims = ["supplied record fixture"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([7; 32]), &claims);
        let request = FinalRecordsRequest {
            basis: &basis,
            changes: &changes,
            included_totals: &included_totals,
            catalogue: &catalogue,
            publications: &publications,
        };
        let mut output = Vec::new();
        assert!(matches!(
            write_final_records(&request, &mut output).outcome(),
            FinalRecordsOutcome::Framed { .. }
        ));
        let expected_prefix = measure(records).unwrap().bytes;
        output.truncate(expected_prefix);
        output
    }

    /// ´test:unit:private-frame-bytes´
    #[test]
    fn private_frame_bytes() {
        // (´verif:fframe:bytes´)
        let mut scalar = [0; 128];
        let mut writer = Writer {
            bytes: &mut scalar,
            at: 0,
        };
        writer.u64(0);
        writer.u64(u64::MAX);
        writer.b(&[1]);
        writer.u(2);
        writer.b(&[1]);
        writer.b(&[]);
        assert_eq!(
            &scalar[..50],
            &[
                0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0,
                0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0,
            ]
        );
        assert_eq!(l_size(&[1, 0]), Ok(25));
        assert_eq!(optional_size(true, 32), Ok(41));
        assert_eq!(
            coordinate_size(Coordinate {
                endpoint: Some(TransactionId::from_bytes([1; 32])),
                window: [2; 32]
            }),
            Ok(97)
        );

        let asset_bytes: [u8; 32] = core::array::from_fn(|i| i as u8);
        let handle_bytes: [u8; 32] = core::array::from_fn(|i| 255 - i as u8);
        let asset = NativeAsset::from_bytes(asset_bytes);
        let target = BurnTarget::from_bytes(asset_bytes);
        let handle = TransactionId::from_bytes(handle_bytes);
        let nine = GrossMagnitude::new(&[0, 9]);
        let records = [
            RecordRef::Gross {
                target: &target,
                total: &nine,
            },
            RecordRef::Gap {
                asset: &asset,
                handle,
                value: None,
            },
        ];
        let actual = bytes(&records);
        let mut expected = Vec::new();
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 32]);
        expected.extend_from_slice(&asset_bytes);
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 0, 1, 9]);
        expected.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0, 64]);
        expected.extend_from_slice(&asset_bytes);
        expected.extend_from_slice(&handle_bytes);
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(actual, expected);
        assert_eq!(actual.len(), 141);
        // (´calc:fframe:fixtures´) A zero inclusion is a distinct present kind-06 frame.
        let zero = GrossMagnitude::new(&[]);
        let with_included = bytes(&[
            records[0],
            records[1],
            RecordRef::IncludedTotal {
                target: &target,
                total: &zero,
            },
        ]);
        expected.push(6);
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 32]);
        expected.extend_from_slice(&asset_bytes);
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(with_included, expected);
        assert_eq!(with_included.len(), 200);

        let origin = NativeOutpoint {
            transaction: handle,
            index: 2,
        };
        let frontier = NativeOutpoint {
            transaction: TransactionId::from_bytes([3; 32]),
            index: 4,
        };
        let coordinate = Coordinate {
            endpoint: Some(handle),
            window: [4; 32],
        };
        let token = RecordRef::Token {
            asset: &asset,
            value: TokenValue {
                origin,
                frontier,
                continuity: 1,
                current: coordinate,
                first_gap: Some(handle),
                last_gap: Some(handle),
            },
        };
        let token_bytes = bytes(&[token]);
        assert_eq!(token_bytes.len(), 374);
        assert_eq!(token_bytes[0], 1);
        assert_eq!(&token_bytes[9..41], &asset_bytes);
        assert_eq!(&token_bytes[41..49], &325u64.to_be_bytes());
        assert_eq!(token_bytes[49], 1);
        assert_eq!(&token_bytes[50..58], &316u64.to_be_bytes());
        assert_eq!(&token_bytes[58..66], &6u64.to_be_bytes());
        assert_eq!(&token_bytes[66..74], &40u64.to_be_bytes());
        assert_eq!(&token_bytes[74..106], &handle_bytes);
        assert_eq!(&token_bytes[106..114], &2u64.to_be_bytes());
        assert_eq!(&token_bytes[114..122], &40u64.to_be_bytes());
        assert_eq!(&token_bytes[122..154], &[3; 32]);
        assert_eq!(&token_bytes[154..162], &4u64.to_be_bytes());
        assert_eq!(&token_bytes[162..171], &[0, 0, 0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(&token_bytes[171..179], &97u64.to_be_bytes());
        assert_eq!(&token_bytes[179..187], &2u64.to_be_bytes());
        assert_eq!(&token_bytes[187..196], &[0, 0, 0, 0, 0, 0, 0, 41, 1]);
        assert_eq!(&token_bytes[196..204], &32u64.to_be_bytes());
        assert_eq!(&token_bytes[204..236], &handle_bytes);
        assert_eq!(&token_bytes[236..244], &32u64.to_be_bytes());
        assert_eq!(&token_bytes[244..276], &[4; 32]);
        for (start, end) in [(276, 325), (325, 374)] {
            assert_eq!(
                &token_bytes[start..start + 9],
                &[0, 0, 0, 0, 0, 0, 0, 41, 1]
            );
            assert_eq!(&token_bytes[start + 9..start + 17], &32u64.to_be_bytes());
            assert_eq!(&token_bytes[start + 17..end], &handle_bytes);
        }
        let absent_token = RecordRef::Token {
            asset: &asset,
            value: TokenValue {
                origin,
                frontier,
                continuity: 1,
                current: Coordinate {
                    endpoint: None,
                    window: [4; 32],
                },
                first_gap: None,
                last_gap: None,
            },
        };
        let absent_bytes = bytes(&[absent_token]);
        assert_eq!(absent_bytes.len(), 254);
        assert_eq!(&absent_bytes[171..180], &[0, 0, 0, 0, 0, 0, 0, 57, 0]);
        assert_eq!(&absent_bytes[236..245], &[0, 0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(&absent_bytes[245..254], &[0, 0, 0, 0, 0, 0, 0, 1, 0]);
        let gap = RecordRef::Gap {
            asset: &asset,
            handle,
            value: Some(GapValue {
                preceding: None,
                following: Some(handle),
                attached: coordinate,
            }),
        };
        let gap_bytes = bytes(&[gap]);
        assert_eq!(gap_bytes.len(), 261);
        assert_eq!(gap_bytes[0], 2);
        assert_eq!(&gap_bytes[9..41], &asset_bytes);
        assert_eq!(&gap_bytes[41..73], &handle_bytes);
        assert_eq!(&gap_bytes[73..82], &[0, 0, 0, 0, 0, 0, 0, 180, 1]);
        assert_eq!(
            &gap_bytes[82..98],
            &[0, 0, 0, 0, 0, 0, 0, 171, 0, 0, 0, 0, 0, 0, 0, 3]
        );
        assert_eq!(&gap_bytes[98..107], &[0, 0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(&gap_bytes[107..116], &[0, 0, 0, 0, 0, 0, 0, 41, 1]);
        assert_eq!(&gap_bytes[116..124], &32u64.to_be_bytes());
        assert_eq!(&gap_bytes[124..156], &handle_bytes);
        assert_eq!(&gap_bytes[156..164], &97u64.to_be_bytes());
        assert_eq!(&gap_bytes[164..172], &2u64.to_be_bytes());
        assert_eq!(&gap_bytes[172..261], &token_bytes[187..276]);
        let window_identity = [5; 32];
        let window_names = [[1; 32], [2; 32]];
        let window = RecordRef::Window {
            identity: &window_identity,
            names: &window_names,
        };
        let window_bytes = bytes(&[window]);
        assert_eq!(window_bytes.len(), 146);
        assert_eq!(window_bytes[0], 3);
        assert_eq!(&window_bytes[9..41], &window_identity);
        assert_eq!(
            &window_bytes[41..58],
            &[0, 0, 0, 0, 0, 0, 0, 97, 1, 0, 0, 0, 0, 0, 0, 0, 88]
        );
        assert_eq!(
            &window_bytes[58..74],
            &[0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 32]
        );
        assert_eq!(&window_bytes[74..106], &[1; 32]);
        assert_eq!(&window_bytes[106..114], &32u64.to_be_bytes());
        assert_eq!(&window_bytes[114..146], &[2; 32]);
        let name = [6; 32];
        let keyset = RecordRef::KeySet {
            name: &name,
            established_length: 257,
        };
        let keyset_bytes = bytes(&[keyset]);
        assert_eq!(keyset_bytes.len(), 66);
        assert_eq!(keyset_bytes[0], 4);
        assert_eq!(&keyset_bytes[9..41], &name);
        assert_eq!(
            &keyset_bytes[41..58],
            &[0, 0, 0, 0, 0, 0, 0, 17, 1, 0, 0, 0, 0, 0, 0, 0, 8]
        );
        assert_eq!(&keyset_bytes[58..66], &257u64.to_be_bytes());
        let publication = RecordRef::Publication {
            position: u64::MAX,
            value: PublicationValue {
                family: PublicationFamily::Entry,
                predecessor: Some(&name),
                name: &name,
                established_length: 257,
            },
        };
        let publication_bytes = bytes(&[publication]);
        assert_eq!(publication_bytes.len(), 156);
        assert_eq!(publication_bytes[0], 5);
        assert_eq!(&publication_bytes[9..17], &u64::MAX.to_be_bytes());
        assert_eq!(
            &publication_bytes[17..34],
            &[0, 0, 0, 0, 0, 0, 0, 131, 1, 0, 0, 0, 0, 0, 0, 0, 122]
        );
        assert_eq!(
            &publication_bytes[34..51],
            &[0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 1, 1]
        );
        assert_eq!(&publication_bytes[51..60], &[0, 0, 0, 0, 0, 0, 0, 41, 1]);
        assert_eq!(&publication_bytes[60..68], &32u64.to_be_bytes());
        assert_eq!(&publication_bytes[68..100], &name);
        assert_eq!(&publication_bytes[100..108], &32u64.to_be_bytes());
        assert_eq!(&publication_bytes[108..140], &name);
        assert_eq!(&publication_bytes[140..148], &8u64.to_be_bytes());
        assert_eq!(&publication_bytes[148..156], &257u64.to_be_bytes());
        let origin_publication = RecordRef::Publication {
            position: 0,
            value: PublicationValue {
                family: PublicationFamily::Origin,
                predecessor: None,
                name: &name,
                established_length: 0,
            },
        };
        let origin_bytes = bytes(&[origin_publication]);
        assert_eq!(origin_bytes.len(), 116);
        assert_eq!(&origin_bytes[9..17], &0u64.to_be_bytes());
        assert_eq!(
            &origin_bytes[34..60],
            &[
                0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0
            ]
        );
        assert_eq!(&origin_bytes[68..100], &name);
        assert_eq!(&origin_bytes[108..116], &0u64.to_be_bytes());
    }

    /// ´test:unit:private-frame-controls´
    #[test]
    fn private_frame_controls() {
        // (´verif:fframe:controls´)
        let asset = NativeAsset::from_bytes([1; 32]);
        let target = BurnTarget::from_bytes([1; 32]);
        let name = [2; 32];
        let zero = GrossMagnitude::new(&[]);
        let one = GrossMagnitude::new(&[1]);
        let valid = RecordRef::Gross {
            target: &target,
            total: &one,
        };
        let bad = RecordRef::Gross {
            target: &target,
            total: &zero,
        };
        // (´verif:fframe:controls´) Present zero has the same 59-byte frame extent.
        assert_eq!(bytes(&[bad]).len(), 59);
        let bad_name = RecordRef::KeySet {
            name: &name[..31],
            established_length: 1,
        };
        let bad_continuity = RecordRef::Token {
            asset: &asset,
            value: TokenValue {
                origin: NativeOutpoint {
                    transaction: TransactionId::from_bytes([3; 32]),
                    index: 0,
                },
                frontier: NativeOutpoint {
                    transaction: TransactionId::from_bytes([4; 32]),
                    index: 0,
                },
                continuity: 0,
                current: Coordinate {
                    endpoint: None,
                    window: [5; 32],
                },
                first_gap: None,
                last_gap: None,
            },
        };
        let mut destination = [0xa5; 256];
        for records in [
            &[valid, valid][..],
            &[valid, bad_name],
            &[valid, bad_continuity],
        ] {
            assert!(matches!(
                write(records, &mut destination),
                Err(FrameError::Refused(_))
            ));
            assert!(destination.iter().all(|b| *b == 0xa5));
        }
        let reversed = [
            RecordRef::KeySet {
                name: &name,
                established_length: 1,
            },
            valid,
        ];
        assert_eq!(
            write(&reversed, &mut destination),
            Err(FrameError::Refused(FrameRefused::RecordOrder))
        );
        assert!(destination.iter().all(|b| *b == 0xa5));
        assert_eq!(
            sum(usize::MAX, 1),
            Err(FrameError::Unable(FrameUnable::Length))
        );
        let measured = FrameSize {
            count: 1,
            bytes: 59,
        };
        assert!(!same_measure(
            FrameResult {
                count: 1,
                written: 58
            },
            measured
        ));
        #[cfg(debug_assertions)]
        {
            assert!(std::panic::catch_unwind(|| completed(measured, 58)).is_err());
        }
    }
}
