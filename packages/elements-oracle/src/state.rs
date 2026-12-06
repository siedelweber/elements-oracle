//! Exact gross totals over supplied coverage (´def:ftotals:amount´) (´sig:ftotals:patch´).

use std::collections::{BTreeMap, BTreeSet};
use std::mem::size_of;

use elements_witness_types::{NativeAsset, OutputSubject, TransactionId};

use crate::border::{Dimension, LocalBudget, LocalCeilings, LocalUsage, MeterFault};
use crate::predicates::BurnContribution;

pub(crate) mod final_records;

/// A shortest, nonempty unsigned big-endian magnitude (´def:ftotals:amount´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrossMagnitude {
    bytes: Vec<u8>,
    reservation: usize,
}

impl GrossMagnitude {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn new(input: &[u8], budget: &mut LocalBudget) -> Result<Self, MeterFault> {
        budget.reserve_work(input.len())?;
        let suffix = input
            .iter()
            .position(|byte| *byte != 0)
            .map_or(&[][..], |index| &input[index..]);
        let len = suffix.len().max(1);
        let reservation = vector_charge(len)?;
        if !suffix.is_empty() {
            budget.reserve_work(suffix.len())?;
        }
        budget.reserve_resident(reservation)?;
        let mut bytes = Vec::with_capacity(len);
        if suffix.is_empty() {
            bytes.push(0);
        } else {
            bytes.extend_from_slice(suffix);
        }
        Ok(Self { bytes, reservation })
    }

    fn is_zero(&self) -> bool {
        self.bytes == [0]
    }
}

/// Exact addition reserves a full result before calculating (´alg:ftotals:add´).
fn add(
    left: &GrossMagnitude,
    right: &GrossMagnitude,
    budget: &mut LocalBudget,
) -> Result<GrossMagnitude, MeterFault> {
    let len = left
        .bytes
        .len()
        .max(right.bytes.len())
        .checked_add(1)
        .ok_or(MeterFault::Unrepresentable(Dimension::ResidentBytes))?;
    let reservation = vector_charge(len)?;
    let work = len
        .checked_mul(4)
        .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))?;
    budget.reserve_work(work)?;
    budget.reserve_resident(reservation)?;
    let mut bytes = vec![0; len];
    let mut carry = 0u16;
    for offset in 0..len - 1 {
        let a = left
            .bytes
            .len()
            .checked_sub(offset + 1)
            .map_or(0, |index| left.bytes[index]);
        let b = right
            .bytes
            .len()
            .checked_sub(offset + 1)
            .map_or(0, |index| right.bytes[index]);
        let sum = u16::from(a) + u16::from(b) + carry;
        bytes[len - 1 - offset] = sum as u8;
        carry = sum >> 8;
    }
    bytes[0] = carry as u8;
    if bytes[0] == 0 {
        bytes.remove(0);
    }
    Ok(GrossMagnitude { bytes, reservation })
}

// Vec::with_capacity requests at least the byte count; 8192 bytes above it
// cover one 4096-byte page round-up plus allocator metadata and alignment on
// this toolchain's glibc system allocator (´bound:ftotals:memory´) (´cav:rvalues:allocation´).
fn vector_charge(len: usize) -> Result<usize, MeterFault> {
    len.checked_add(8192)
        .ok_or(MeterFault::Unrepresentable(Dimension::ResidentBytes))
}

// Rust's BTreeMap/BTreeSet use bounded-size nodes; 8192 bytes per inserted key
// cumulatively exceeds every node those insertions allocate, including
// cascading splits, with allocator overhead and fragmentation here.
// (´bound:ftotals:memory´) (´cav:rvalues:allocation´)
const NODE_CHARGE: usize = 8192;

// Ordered lookup may compare up to 11 keys at each level of the standard B-tree.
// Its height is at most ceil(log2(n+1)); charge every possible 40-byte key
// comparison and inspected entry before calling the map or set. An insertion
// also copies at each level: shifting a node and splitting it move at most
// twice twelve slots, each up to a 64-byte entry and 16 bytes of edge and
// parent links (´alg:ftotals:account´).
// (´alg:oborder:charge´) (´bound:ftotals:memory´)
fn ordered_work(len: usize) -> Result<usize, MeterFault> {
    let levels = usize::BITS
        .checked_sub(
            len.checked_add(1)
                .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))?
                .leading_zeros(),
        )
        .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))? as usize;
    levels
        .max(1)
        .checked_mul(11 * (40 + 1) + 2 * 12 * (64 + 16))
        .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PriorTotal<'a> {
    Present(&'a [u8]),
    Absent,
    Missing,
}

/// A caller-supplied predecessor and new-reach batch (´def:ftotals:input´).
pub struct GrossRequest<'a, B> {
    pub basis: &'a B,
    pub priors: &'a [(NativeAsset, PriorTotal<'a>)],
    pub contributions: &'a [BurnContribution<'a>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GrossRefused {
    DuplicatePrior(NativeAsset),
    NonpositivePrior(NativeAsset),
    DuplicateOutput(OutputSubject),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GrossUnable {
    MissingPrior(NativeAsset),
    Exhausted(Dimension),
    Unrepresentable(Dimension),
}

impl From<MeterFault> for GrossUnable {
    fn from(value: MeterFault) -> Self {
        match value {
            MeterFault::Exhausted(dimension) => Self::Exhausted(dimension),
            MeterFault::Unrepresentable(dimension) => Self::Unrepresentable(dimension),
        }
    }
}

/// Private ordered changes with their live resident charge (´sig:ftotals:patch´).
pub struct GrossPatch {
    entries: BTreeMap<NativeAsset, GrossMagnitude>,
    resident_reservation: usize,
}

impl GrossPatch {
    pub fn entries(&self) -> impl Iterator<Item = (&NativeAsset, &GrossMagnitude)> {
        self.entries.iter()
    }

    pub const fn resident_reservation(&self) -> usize {
        self.resident_reservation
    }
}

pub enum GrossOutcome {
    Prepared(GrossPatch),
    Refused(GrossRefused),
    Unable(GrossUnable),
}

pub struct GrossReply<'a, B> {
    basis: &'a B,
    usage: LocalUsage,
    outcome: GrossOutcome,
}

impl<'a, B> GrossReply<'a, B> {
    pub const fn basis(&self) -> &'a B {
        self.basis
    }

    pub const fn usage(&self) -> LocalUsage {
        self.usage
    }

    pub const fn outcome(&self) -> &GrossOutcome {
        &self.outcome
    }
}

fn same_basis<B>(reply: &GrossReply<'_, B>, request: &GrossRequest<'_, B>) -> bool {
    std::ptr::eq(reply.basis, request.basis)
}

fn prepared<'a, B>(
    request: &GrossRequest<'a, B>,
    basis: &'a B,
    budget: &LocalBudget,
    patch: GrossPatch,
) -> GrossReply<'a, B> {
    let reply = GrossReply {
        basis,
        usage: budget.usage(),
        outcome: GrossOutcome::Prepared(patch),
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_basis(&reply, request));
    reply
}

fn asset_update_matches(key: NativeAsset, source: NativeAsset, output: NativeAsset) -> bool {
    key == source && key == output
}

fn insert_update(
    entries: &mut BTreeMap<NativeAsset, GrossMagnitude>,
    key: NativeAsset,
    source: NativeAsset,
    output: NativeAsset,
    value: GrossMagnitude,
) -> Option<GrossMagnitude> {
    // (´inv:composition:exact-amounts´)
    debug_assert!(asset_update_matches(key, source, output));
    entries.insert(key, value)
}

pub fn prepare_gross<'a, B>(
    request: &GrossRequest<'a, B>,
    ceilings: LocalCeilings,
) -> GrossReply<'a, B> {
    let mut budget = LocalBudget::new(ceilings);
    let outcome = prepare_with_budget(request, &mut budget);
    match outcome {
        GrossOutcome::Prepared(patch) => prepared(request, request.basis, &budget, patch),
        outcome => GrossReply {
            basis: request.basis,
            usage: budget.usage(),
            outcome,
        },
    }
}

/// Composition point for a future shared movement account (´alg:ftotals:account´).
pub(crate) fn prepare_with_budget<B>(
    request: &GrossRequest<'_, B>,
    budget: &mut LocalBudget,
) -> GrossOutcome {
    let resident_start = budget.usage().resident_bytes;
    let temp_start = budget.usage().temporary_bytes;
    let result = prepare_inner(request, budget);
    if !matches!(result, GrossOutcome::Prepared(_)) {
        let resident = budget.usage().resident_bytes - resident_start;
        let temporary = budget.usage().temporary_bytes - temp_start;
        budget.release_resident(usize::try_from(resident).expect("owned reservation fits usize"));
        budget.release_temp(usize::try_from(temporary).expect("temporary reservation fits usize"));
    }
    result
}

fn prepare_inner<B>(request: &GrossRequest<'_, B>, budget: &mut LocalBudget) -> GrossOutcome {
    let mut run =
        || -> Result<GrossPatch, GrossOutcome> {
            let mut entries: BTreeMap<NativeAsset, GrossMagnitude> = BTreeMap::new();
            let mut seen: BTreeSet<(TransactionId, u64)> = BTreeSet::new();
            let mut prior_keys = BTreeSet::new();
            let temp_start = budget.usage().temporary_bytes;
            let resident_start = budget.usage().resident_bytes;
            let fixed = size_of::<GrossRequest<'_, B>>()
                .checked_add(size_of::<GrossPatch>())
                .and_then(|n| n.checked_add(512))
                .ok_or(GrossOutcome::Unable(GrossUnable::Unrepresentable(
                    Dimension::TemporaryBytes,
                )))?;
            budget
                .reserve_temp(fixed)
                .map_err(|error| GrossOutcome::Unable(error.into()))?;
            for (asset, total) in request.priors {
                budget
                    .input(33)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_work(33)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                if let PriorTotal::Present(bytes) = total {
                    budget
                        .input(bytes.len())
                        .map_err(|error| GrossOutcome::Unable(error.into()))?;
                    budget
                        .reserve_work(bytes.len())
                        .map_err(|error| GrossOutcome::Unable(error.into()))?;
                    if bytes.iter().all(|byte| *byte == 0) {
                        return Err(GrossOutcome::Refused(GrossRefused::NonpositivePrior(
                            *asset,
                        )));
                    }
                }
                budget
                    .reserve_work(
                        ordered_work(prior_keys.len())
                            .map_err(|error| GrossOutcome::Unable(error.into()))?,
                    )
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_temp(NODE_CHARGE)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                if !prior_keys.insert(*asset) {
                    budget.release_temp(NODE_CHARGE);
                    return Err(GrossOutcome::Refused(GrossRefused::DuplicatePrior(*asset)));
                }
            }
            for contribution in request.contributions {
                let asset = contribution.raw_asset();
                let subject = contribution.subject();
                let magnitude = contribution.magnitude();
                budget
                    .input(
                        72usize
                            .checked_add(magnitude.len())
                            .ok_or(GrossOutcome::Unable(GrossUnable::Unrepresentable(
                                Dimension::InputBytes,
                            )))?,
                    )
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_work(72)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_work(
                        ordered_work(seen.len())
                            .map_err(|error| GrossOutcome::Unable(error.into()))?,
                    )
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_temp(NODE_CHARGE)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                if !seen.insert((subject.transaction, subject.index)) {
                    budget.release_temp(NODE_CHARGE);
                    return Err(GrossOutcome::Refused(GrossRefused::DuplicateOutput(
                        subject,
                    )));
                }
                budget
                    .reserve_work(request.priors.len().checked_mul(33).ok_or(
                        GrossOutcome::Unable(GrossUnable::Unrepresentable(Dimension::WorkUnits)),
                    )?)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                let prior = request
                    .priors
                    .iter()
                    .find(|(candidate, _)| *candidate == asset)
                    .ok_or(GrossOutcome::Unable(GrossUnable::MissingPrior(asset)))?;
                if prior.1 == PriorTotal::Missing {
                    return Err(GrossOutcome::Unable(GrossUnable::MissingPrior(asset)));
                }
                let amount = GrossMagnitude::new(magnitude, budget)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                if amount.is_zero() {
                    budget.release_resident(amount.reservation);
                    continue;
                }
                let two_ordered_ops = ordered_work(entries.len())
                    .and_then(|charge| {
                        charge
                            .checked_mul(2)
                            .ok_or(MeterFault::Unrepresentable(Dimension::WorkUnits))
                    })
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget
                    .reserve_work(two_ordered_ops)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                let old = if let Some(value) = entries.get(&asset) {
                    GrossMagnitude::new(value.as_bytes(), budget)
                        .map_err(|error| GrossOutcome::Unable(error.into()))?
                } else {
                    let bytes = match prior.1 {
                        PriorTotal::Present(bytes) => bytes,
                        PriorTotal::Absent => &[],
                        PriorTotal::Missing => unreachable!(),
                    };
                    budget
                        .reserve_temp(NODE_CHARGE)
                        .map_err(|error| GrossOutcome::Unable(error.into()))?;
                    budget
                        .transfer_temp_to_resident(NODE_CHARGE)
                        .map_err(|error| GrossOutcome::Unable(error.into()))?;
                    GrossMagnitude::new(bytes, budget)
                        .map_err(|error| GrossOutcome::Unable(error.into()))?
                };
                let sum = add(&old, &amount, budget)
                    .map_err(|error| GrossOutcome::Unable(error.into()))?;
                budget.release_resident(old.reservation);
                budget.release_resident(amount.reservation);
                if let Some(replaced) =
                    insert_update(&mut entries, asset, contribution.raw_asset(), asset, sum)
                {
                    budget.release_resident(replaced.reservation);
                }
            }
            drop(seen);
            drop(prior_keys);
            let temp = budget.usage().temporary_bytes - temp_start;
            budget.release_temp(usize::try_from(temp).expect("temporary reservation fits usize"));
            let resident_reservation =
                usize::try_from(budget.usage().resident_bytes - resident_start)
                    .expect("resident reservation fits usize");
            Ok(GrossPatch {
                entries,
                resident_reservation,
            })
        };
    match run() {
        Ok(patch) => GrossOutcome::Prepared(patch),
        Err(outcome) => outcome,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::{
        AssumedFixtureBasis, BurnResult, Family, FamilyFields, FamilyObservation, burn,
    };
    use crate::records::{RecordRef, measure, write};
    use elements_witness_types::{AssetField, BlockHash, OutputFields, Sign, ValueField};

    fn ceilings() -> LocalCeilings {
        LocalCeilings {
            input_bytes: u64::MAX,
            work_units: u64::MAX,
            temporary_bytes: u64::MAX,
            resident_bytes: u64::MAX,
            output_bytes: u64::MAX,
        }
    }

    fn contribution<'a>(
        subject: OutputSubject,
        asset: NativeAsset,
        amount: &'a [u8],
    ) -> BurnContribution<'a> {
        let payload = core::array::from_fn(|i| asset.as_bytes()[31 - i]);
        let mut budget = LocalBudget::new(ceilings());
        let BurnResult::Contribution(result) = burn(
            subject,
            OutputFields::new(
                &[],
                AssetField::Explicit(asset),
                ValueField::Explicit {
                    sign: Sign::Positive,
                    magnitude: amount,
                },
            ),
            FamilyObservation::FamilyFields(FamilyFields {
                family: Family::Burn,
                major: 0,
                minor: 0,
                patch: 0,
                value: payload,
            }),
            asset,
            &mut budget,
        )
        .unwrap() else {
            panic!("qualified fixture")
        };
        result
    }

    /// ´test:unit:exact-gross-addition´
    #[test]
    fn exact_gross_addition() {
        // (´verif:ftotals:add´)
        let mut budget = LocalBudget::new(ceilings());
        let eight_ff = [255; 8];
        let one = GrossMagnitude::new(&[0, 0, 1], &mut budget).unwrap();
        let big = GrossMagnitude::new(&eight_ff, &mut budget).unwrap();
        let total = add(&big, &one, &mut budget).unwrap();
        assert_eq!(total.as_bytes(), &[1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let zero = GrossMagnitude::new(&[], &mut budget).unwrap();
        assert_eq!(zero.as_bytes(), &[0]);
        assert_eq!(add(&zero, &one, &mut budget).unwrap().as_bytes(), &[1]);
        let uneven = GrossMagnitude::new(&[1, 255], &mut budget).unwrap();
        assert_eq!(add(&uneven, &one, &mut budget).unwrap().as_bytes(), &[2, 0]);
        let original = big.as_bytes().to_vec();
        let mut tight = LocalBudget::new(LocalCeilings {
            resident_bytes: 0,
            ..ceilings()
        });
        assert_eq!(
            add(&big, &one, &mut tight).err(),
            Some(MeterFault::Exhausted(Dimension::ResidentBytes))
        );
        assert_eq!(big.as_bytes(), original);
        assert_eq!(one.as_bytes(), &[1]);
    }

    /// ´test:unit:gross-patch-isolation´
    #[test]
    fn gross_patch_isolation() {
        // (´verif:ftotals:patch´)
        let claims = ["supplied predecessor coverage"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let a = NativeAsset::from_bytes([1; 32]);
        let b = NativeAsset::from_bytes([2; 32]);
        let first = OutputSubject::new(TransactionId::from_bytes([3; 32]), 0);
        let second = OutputSubject::new(TransactionId::from_bytes([4; 32]), 0);
        let c1 = contribution(first, a, &[2]);
        let c0 = contribution(second, b, &[0]);
        let priors = [(a, PriorTotal::Present(&[7])), (b, PriorTotal::Absent)];
        let contributions = [c1, c0];
        let request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &contributions,
        };
        let answer = prepare_gross(&request, ceilings());
        let GrossOutcome::Prepared(patch) = answer.outcome() else {
            panic!("prepared")
        };
        assert!(std::ptr::eq(answer.basis(), &basis));
        assert_eq!(
            patch
                .entries()
                .map(|(asset, total)| (*asset, total.as_bytes().to_vec()))
                .collect::<Vec<_>>(),
            vec![(a, vec![9])]
        );
        assert!(answer.usage().resident_bytes > 0);
        assert_eq!(answer.usage().temporary_bytes, 0);
        let empty: [BurnContribution<'_>; 0] = [];
        let empty_request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &empty,
        };
        assert!(
            matches!(prepare_gross(&empty_request, ceilings()).outcome(), GrossOutcome::Prepared(patch) if patch.entries().next().is_none())
        );

        let c2 = contribution(second, b, &[3]);
        let pair = [c1, c2];
        let reverse = [c2, c1];
        let p1 = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &pair,
        };
        let p2 = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &reverse,
        };
        let ordered = prepare_gross(&p1, ceilings());
        let reversed = prepare_gross(&p2, ceilings());
        let GrossOutcome::Prepared(x) = ordered.outcome() else {
            panic!("prepared")
        };
        let GrossOutcome::Prepared(y) = reversed.outcome() else {
            panic!("prepared")
        };
        assert_eq!(
            x.entries()
                .map(|(a, n)| (*a, n.as_bytes().to_vec()))
                .collect::<Vec<_>>(),
            y.entries()
                .map(|(a, n)| (*a, n.as_bytes().to_vec()))
                .collect::<Vec<_>>()
        );
        let duplicate = [c1, c1];
        let duplicate_request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &duplicate,
        };
        assert!(
            matches!(prepare_gross(&duplicate_request, ceilings()).outcome(), GrossOutcome::Refused(GrossRefused::DuplicateOutput(s)) if *s == first)
        );
        let missing = [(a, PriorTotal::Missing), (b, PriorTotal::Absent)];
        let missing_request = GrossRequest {
            basis: &basis,
            priors: &missing,
            contributions: &contributions,
        };
        assert!(
            matches!(prepare_gross(&missing_request, ceilings()).outcome(), GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == a)
        );
        let omitted = [(b, PriorTotal::Absent)];
        let omitted_request = GrossRequest {
            basis: &basis,
            priors: &omitted,
            contributions: &contributions,
        };
        assert!(
            matches!(prepare_gross(&omitted_request, ceilings()).outcome(), GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == a)
        );
        let tight = LocalCeilings {
            resident_bytes: 35_000,
            ..ceilings()
        };
        let failed = prepare_gross(&p1, tight);
        assert!(matches!(
            failed.outcome(),
            GrossOutcome::Unable(GrossUnable::Exhausted(Dimension::ResidentBytes))
        ));
        assert_eq!(failed.usage().resident_bytes, 0);
        assert_eq!(priors[0], (a, PriorTotal::Present(&[7])));

        // (´inv:oracleanswers:grounds´) (´inv:composition:exact-amounts´)
        let other_basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([2; 32]), &claims);
        let wrong = GrossReply {
            basis: &other_basis,
            usage: answer.usage(),
            outcome: GrossOutcome::Prepared(GrossPatch {
                entries: BTreeMap::new(),
                resident_reservation: 0,
            }),
        };
        assert!(!same_basis(&wrong, &request));
        assert!(!asset_update_matches(a, b, a));
        #[cfg(debug_assertions)]
        {
            assert!(
                std::panic::catch_unwind(|| {
                    let wrong_request = GrossRequest {
                        basis: &basis,
                        priors: &priors,
                        contributions: &empty,
                    };
                    let _ = prepared(
                        &wrong_request,
                        &other_basis,
                        &LocalBudget::new(ceilings()),
                        GrossPatch {
                            entries: BTreeMap::new(),
                            resident_reservation: 0,
                        },
                    );
                })
                .is_err()
            );
            assert!(
                std::panic::catch_unwind(|| {
                    let _ = insert_update(
                        &mut BTreeMap::new(),
                        a,
                        b,
                        a,
                        GrossMagnitude {
                            bytes: vec![1],
                            reservation: 65,
                        },
                    );
                })
                .is_err()
            );
        }
    }

    /// ´test:unit:computed-total-frame´
    #[test]
    fn computed_total_frame() {
        // (´verif:fframe:integration´)
        let claims = ["supplied predecessor coverage"];
        let basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([1; 32]), &claims);
        let asset = NativeAsset::from_bytes(core::array::from_fn(|i| i as u8));
        let first = OutputSubject::new(TransactionId::from_bytes([1; 32]), 0);
        let second = OutputSubject::new(TransactionId::from_bytes([2; 32]), 0);
        let prior = [(asset, PriorTotal::Present(&[7]))];
        let a = contribution(first, asset, &[1]);
        let b = contribution(second, asset, &[1]);
        let forward = [a, b];
        let reverse = [b, a];
        let mut results = Vec::new();
        for contributions in [&forward[..], &reverse[..]] {
            let request = GrossRequest {
                basis: &basis,
                priors: &prior,
                contributions,
            };
            let answer = prepare_gross(&request, ceilings());
            let GrossOutcome::Prepared(patch) = answer.outcome() else {
                panic!("prepared")
            };
            let records: Vec<_> = patch
                .entries()
                .map(|(asset, total)| RecordRef::Gross { asset, total })
                .collect();
            let mut budget = LocalBudget::new(ceilings());
            let size = measure(&records, &mut budget).unwrap();
            assert_eq!(size.bytes, 59);
            let mut output = vec![0; size.bytes];
            write(&records, &mut output, &mut budget).unwrap();
            assert_eq!(output[0], 0);
            assert_eq!(&output[9..41], asset.as_bytes());
            assert_eq!(
                &output[41..],
                &[0, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 0, 1, 9]
            );
            results.push(output);
        }
        assert_eq!(results[0], results[1]);
        let duplicate = [a, a];
        let request = GrossRequest {
            basis: &basis,
            priors: &prior,
            contributions: &duplicate,
        };
        assert!(
            matches!(prepare_gross(&request, ceilings()).outcome(), GrossOutcome::Refused(GrossRefused::DuplicateOutput(s)) if *s == first)
        );
    }
}
