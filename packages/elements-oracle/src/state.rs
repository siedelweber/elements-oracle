//! Exact gross totals over supplied coverage (´def:ftotals:amount´) (´sig:ftotals:patch´).

use elements_witness_types::{BurnTarget, OutputSubject};

use crate::predicates::BurnContribution;
use crate::storage::{copy_slice, reserve_exact};

pub(crate) mod final_records;

/// A shortest, nonempty unsigned big-endian magnitude (´def:ftotals:amount´).
#[derive(Debug, Eq, PartialEq)]
pub struct GrossMagnitude {
    bytes: Vec<u8>,
}

impl Clone for GrossMagnitude {
    fn clone(&self) -> Self {
        Self {
            bytes: copy_slice(&self.bytes),
        }
    }
}

impl GrossMagnitude {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn new(input: &[u8]) -> Self {
        // (´def:ftotals:amount´) Normalize before sizing and reserving the owned magnitude.
        let suffix = input
            .iter()
            .position(|byte| *byte != 0)
            .map_or(&[][..], |index| &input[index..]);
        let len = suffix.len().max(1);
        let mut bytes = Vec::new();
        reserve_exact(&mut bytes, len);
        if suffix.is_empty() {
            bytes.push(0);
        } else {
            bytes.extend_from_slice(suffix);
        }
        Self { bytes }
    }
}

/// Exact addition reserves a full result before calculating (´alg:ftotals:add´).
fn add(left: &GrossMagnitude, right: &GrossMagnitude) -> GrossMagnitude {
    let len = left
        .bytes
        .len()
        .max(right.bytes.len())
        .checked_add(1)
        .unwrap_or_else(|| panic!("unable to allocate more memory"));
    let mut bytes = Vec::new();
    reserve_exact(&mut bytes, len);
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
        bytes.push(sum as u8);
        carry = sum >> 8;
    }
    if carry != 0 {
        bytes.push(carry as u8);
    }
    bytes.reverse();
    if bytes.is_empty() {
        bytes.push(0);
    }
    GrossMagnitude { bytes }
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
    pub priors: &'a [(BurnTarget, PriorTotal<'a>)],
    pub contributions: &'a [BurnContribution<'a>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GrossRefused {
    DuplicatePrior(BurnTarget),
    DuplicateOutput(OutputSubject),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GrossUnable {
    MissingPrior(BurnTarget),
}

/// Private ordered changes (´sig:ftotals:patch´).
pub struct GrossPatch {
    entries: Vec<(BurnTarget, GrossMagnitude)>,
    included_totals: Vec<(BurnTarget, GrossMagnitude)>,
}

impl GrossPatch {
    pub fn entries(&self) -> impl Iterator<Item = (&BurnTarget, &GrossMagnitude)> {
        self.entries.iter().map(|(asset, value)| (asset, value))
    }

    pub fn included_totals(&self) -> impl Iterator<Item = (&BurnTarget, &GrossMagnitude)> {
        self.included_totals
            .iter()
            .map(|(asset, value)| (asset, value))
    }
}

pub enum GrossOutcome {
    Prepared(GrossPatch),
    Refused(GrossRefused),
    Unable(GrossUnable),
}

pub struct GrossReply<'a, B> {
    basis: &'a B,
    outcome: GrossOutcome,
}

impl<'a, B> GrossReply<'a, B> {
    pub const fn basis(&self) -> &'a B {
        self.basis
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
    patch: GrossPatch,
) -> GrossReply<'a, B> {
    let reply = GrossReply {
        basis,
        outcome: GrossOutcome::Prepared(patch),
    };
    // (´inv:oracleanswers:grounds´)
    debug_assert!(same_basis(&reply, request));
    reply
}

fn insert_update(
    entries: &mut Vec<(BurnTarget, GrossMagnitude)>,
    key: BurnTarget,
    value: GrossMagnitude,
) {
    entries.push((key, value));
}

pub fn prepare_gross<'a, B>(request: &GrossRequest<'a, B>) -> GrossReply<'a, B> {
    // (´sig:ftotals:patch´)
    match prepare_inner(request) {
        GrossOutcome::Prepared(patch) => prepared(request, request.basis, patch),
        outcome => GrossReply {
            basis: request.basis,
            outcome,
        },
    }
}

fn prepare_inner<B>(request: &GrossRequest<'_, B>) -> GrossOutcome {
    // (´alg:ftotals:patch´) Complete each input batch before looking up another phase.
    let mut priors = Vec::new();
    reserve_exact(&mut priors, request.priors.len());
    for (position, (asset, total)) in request.priors.iter().enumerate() {
        priors.push((*asset, *total, position));
    }
    priors.sort_unstable_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()).then(a.2.cmp(&b.2)));
    let duplicate = priors
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| (pair[1].2, pair[1].0))
        .min_by_key(|(position, _)| *position);
    if let Some((_, asset)) = duplicate {
        return GrossOutcome::Refused(GrossRefused::DuplicatePrior(asset));
    }
    priors.dedup_by(|a, b| a.0 == b.0);

    let mut outputs = Vec::new();
    reserve_exact(&mut outputs, request.contributions.len());
    for (position, contribution) in request.contributions.iter().enumerate() {
        let subject = contribution.subject();
        outputs.push((subject.transaction, subject.index, position));
    }
    outputs.sort_unstable_by(|a, b| {
        a.0.as_bytes()
            .cmp(b.0.as_bytes())
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    let duplicate_output = outputs
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0 && pair[0].1 == pair[1].1)
        .map(|pair| pair[1].2)
        .min();
    for (position, contribution) in request.contributions.iter().enumerate() {
        let asset = contribution.target();
        let subject = contribution.subject();
        if duplicate_output == Some(position) {
            return GrossOutcome::Refused(GrossRefused::DuplicateOutput(subject));
        }
        let Ok(found) = priors.binary_search_by(|probe| probe.0.as_bytes().cmp(asset.as_bytes()))
        else {
            return GrossOutcome::Unable(GrossUnable::MissingPrior(asset));
        };
        if priors[found].1 == PriorTotal::Missing {
            return GrossOutcome::Unable(GrossUnable::MissingPrior(asset));
        }
    }
    // (´alg:ftotals:patch´) Source positions preserve the per-asset addition order.
    let mut grouped = Vec::new();
    reserve_exact(&mut grouped, request.contributions.len());
    for (position, contribution) in request.contributions.iter().enumerate() {
        grouped.push((contribution.target(), position));
    }
    grouped.sort_unstable_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()).then(a.1.cmp(&b.1)));
    let mut entries = Vec::new();
    reserve_exact(&mut entries, request.contributions.len());
    let mut included_totals = Vec::new();
    reserve_exact(&mut included_totals, request.contributions.len());
    let mut offset = 0;
    while offset < grouped.len() {
        let asset = grouped[offset].0;
        let prior = priors
            .binary_search_by(|probe| probe.0.as_bytes().cmp(asset.as_bytes()))
            .expect("checked predecessor");
        let prior_total = match priors[prior].1 {
            PriorTotal::Present(bytes) => GrossMagnitude::new(bytes),
            PriorTotal::Absent => GrossMagnitude::new(&[]),
            PriorTotal::Missing => unreachable!("checked predecessor"),
        };
        let mut included = GrossMagnitude::new(&[]);
        while offset < grouped.len() && grouped[offset].0 == asset {
            let contribution = &request.contributions[grouped[offset].1];
            let amount = GrossMagnitude::new(contribution.magnitude());
            included = add(&included, &amount);
            offset += 1;
        }
        let total = add(&prior_total, &included);
        if matches!(priors[prior].1, PriorTotal::Absent) || total != prior_total {
            insert_update(&mut entries, asset, total);
        }
        included_totals.push((asset, included));
    }
    GrossOutcome::Prepared(GrossPatch {
        entries,
        included_totals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::{
        AssumedFixtureBasis, BurnResult, Family, FamilyFields, FamilyObservation, burn,
    };
    use crate::records::RecordRef;
    use crate::state::final_records::{
        FinalRecordChange, FinalRecordsOutcome, FinalRecordsRequest, PriorRecord,
        write_final_records,
    };
    use elements_witness_types::{
        AssetField, BlockHash, BurnTarget, NativeAsset, OutputFields, Sign, TransactionId,
        ValueField,
    };

    fn contribution<'a>(
        subject: OutputSubject,
        target: BurnTarget,
        amount: &'a [u8],
    ) -> BurnContribution<'a> {
        let payload = *target.as_bytes();
        let selected_asset = NativeAsset::from_bytes([7; 32]);
        let BurnResult::Contribution(result) = burn(
            subject,
            OutputFields::new(
                &[],
                AssetField::Explicit(selected_asset),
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
            selected_asset,
        ) else {
            panic!("qualified fixture")
        };
        result
    }

    /// ´test:unit:exact-gross-addition´
    #[test]
    fn exact_gross_addition() {
        // (´verif:ftotals:add´)
        let eight_ff = [255; 8];
        let one = GrossMagnitude::new(&[0, 0, 1]);
        let big = GrossMagnitude::new(&eight_ff);
        let total = add(&big, &one);
        assert_eq!(total.as_bytes(), &[1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let zero = GrossMagnitude::new(&[]);
        assert_eq!(zero.as_bytes(), &[0]);
        assert_eq!(add(&zero, &one).as_bytes(), &[1]);
        let uneven = GrossMagnitude::new(&[1, 255]);
        assert_eq!(add(&uneven, &one).as_bytes(), &[2, 0]);
        let original = big.as_bytes().to_vec();
        assert_eq!(big.as_bytes(), original);
        assert_eq!(one.as_bytes(), &[1]);
        crate::storage::fail_after(Some(0));
        let failed = std::panic::catch_unwind(|| add(&big, &one));
        crate::storage::fail_after(None);
        assert_eq!(
            failed.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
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
        let a = BurnTarget::from_bytes([1; 32]);
        let b = BurnTarget::from_bytes([2; 32]);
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
        let answer = prepare_gross(&request);
        let GrossOutcome::Prepared(patch) = answer.outcome() else {
            panic!("prepared")
        };
        assert!(std::ptr::eq(answer.basis(), &basis));
        assert_eq!(
            patch
                .entries()
                .map(|(asset, total)| (*asset, total.as_bytes().to_vec()))
                .collect::<Vec<_>>(),
            vec![(a, vec![9]), (b, vec![0])]
        );
        assert_eq!(
            patch
                .included_totals()
                .map(|(asset, total)| (*asset, total.as_bytes().to_vec()))
                .collect::<Vec<_>>(),
            vec![(a, vec![2]), (b, vec![0])]
        );
        let empty: [BurnContribution<'_>; 0] = [];
        let empty_request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &empty,
        };
        assert!(
            matches!(prepare_gross(&empty_request).outcome(), GrossOutcome::Prepared(patch) if patch.entries().next().is_none() && patch.included_totals().next().is_none())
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
        let ordered = prepare_gross(&p1);
        let reversed = prepare_gross(&p2);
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
        // (´verif:ftotals:patch´) Reversing contributions preserves included totals too.
        assert_eq!(
            x.included_totals()
                .map(|(target, amount)| (*target, amount.as_bytes().to_vec()))
                .collect::<Vec<_>>(),
            y.included_totals()
                .map(|(target, amount)| (*target, amount.as_bytes().to_vec()))
                .collect::<Vec<_>>()
        );
        let duplicate = [c1, c1];
        let duplicate_request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &duplicate,
        };
        assert!(
            matches!(prepare_gross(&duplicate_request).outcome(), GrossOutcome::Refused(GrossRefused::DuplicateOutput(s)) if *s == first)
        );
        let missing = [(a, PriorTotal::Missing), (b, PriorTotal::Absent)];
        let missing_request = GrossRequest {
            basis: &basis,
            priors: &missing,
            contributions: &contributions,
        };
        assert!(
            matches!(prepare_gross(&missing_request).outcome(), GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == a)
        );
        let omitted = [(b, PriorTotal::Absent)];
        let omitted_request = GrossRequest {
            basis: &basis,
            priors: &omitted,
            contributions: &contributions,
        };
        assert!(
            matches!(prepare_gross(&omitted_request).outcome(), GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == a)
        );
        assert_eq!(priors[0], (a, PriorTotal::Present(&[7])));

        // (´verif:ftotals:patch´) Literal target order does not reverse payload bytes.
        let literal = BurnTarget::from_bytes(core::array::from_fn(|i| i as u8));
        let reversed = BurnTarget::from_bytes(core::array::from_fn(|i| 31 - i as u8));
        let literal_prior = [(literal, PriorTotal::Absent)];
        let literal_contribution = [contribution(first, literal, &[2])];
        let literal_request = GrossRequest {
            basis: &basis,
            priors: &literal_prior,
            contributions: &literal_contribution,
        };
        assert!(matches!(prepare_gross(&literal_request).outcome(),
            GrossOutcome::Prepared(patch) if patch.entries().next().is_some_and(|(key, value)| *key == literal && value.as_bytes() == [2])));
        let reverse_prior = [(reversed, PriorTotal::Absent)];
        let reverse_request = GrossRequest {
            priors: &reverse_prior,
            ..literal_request
        };
        assert!(matches!(prepare_gross(&reverse_request).outcome(),
            GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == literal));

        // (´verif:ftotals:account´) The second group's magnitude follows one private sum.
        crate::storage::fail_after(Some(10));
        let failed = std::panic::catch_unwind(|| prepare_gross(&p1));
        crate::storage::fail_after(None);
        assert_eq!(
            failed.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(priors[0], (a, PriorTotal::Present(&[7])));
        assert_eq!(pair[0].subject(), first);

        // (´verif:ftotals:patch´) Priors, outputs, grouped references and the
        // cumulative result reserve first; the fifth reservation is the included result.
        crate::storage::fail_after(Some(4));
        let failed = std::panic::catch_unwind(|| prepare_gross(&p1));
        crate::storage::fail_after(None);
        assert_eq!(
            failed.err().unwrap().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        assert_eq!(priors[0], (a, PriorTotal::Present(&[7])));
        assert_eq!(pair[0].subject(), first);

        // (´verif:ftotals:patch´) Source-position precedence survives sorting.
        let repeated_prior = [(a, PriorTotal::Absent), (a, PriorTotal::Absent)];
        let later_bad = [
            repeated_prior[0],
            repeated_prior[1],
            (b, PriorTotal::Present(&[0])),
        ];
        let prior_request = GrossRequest {
            basis: &basis,
            priors: &later_bad,
            contributions: &empty,
        };
        assert!(matches!(
            prepare_gross(&prior_request).outcome(),
            GrossOutcome::Refused(GrossRefused::DuplicatePrior(key)) if *key == a
        ));
        let same_position = [repeated_prior[0], (a, PriorTotal::Present(&[0]))];
        let prior_request = GrossRequest {
            priors: &same_position,
            ..prior_request
        };
        assert!(matches!(
            prepare_gross(&prior_request).outcome(),
            GrossOutcome::Refused(GrossRefused::DuplicatePrior(key)) if *key == a
        ));

        // (´verif:ftotals:patch´) A present zero is distinct from absent coverage.
        let zero_prior = [(a, PriorTotal::Present(&[0, 0]))];
        let zero_contribution = [contribution(first, a, &[0])];
        let zero_reply = prepare_gross(&GrossRequest {
            basis: &basis,
            priors: &zero_prior,
            contributions: &zero_contribution,
        });
        assert!(matches!(zero_reply.outcome(), GrossOutcome::Prepared(patch)
            if patch.entries().next().is_none()
                && patch.included_totals().next().is_some_and(|(key, value)| *key == a && value.as_bytes() == [0])));

        let unknown = BurnTarget::from_bytes([9; 32]);
        let earlier_missing = contribution(first, unknown, &[1]);
        let repeated_later = [earlier_missing, c1, c1];
        let contribution_request = GrossRequest {
            basis: &basis,
            priors: &priors,
            contributions: &repeated_later,
        };
        assert!(matches!(
            prepare_gross(&contribution_request).outcome(),
            GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == unknown
        ));
        let zero_unknown = contribution(second, unknown, &[0]);
        let zero_contributions = [zero_unknown];
        let zero_request = GrossRequest {
            contributions: &zero_contributions,
            ..contribution_request
        };
        assert!(matches!(
            prepare_gross(&zero_request).outcome(),
            GrossOutcome::Unable(GrossUnable::MissingPrior(key)) if *key == unknown
        ));
        let repeated_missing = [c1, earlier_missing];
        let contribution_request = GrossRequest {
            contributions: &repeated_missing,
            ..contribution_request
        };
        assert!(matches!(
            prepare_gross(&contribution_request).outcome(),
            GrossOutcome::Refused(GrossRefused::DuplicateOutput(subject)) if *subject == first
        ));

        let same_amount = contribution(second, a, &[2]);
        let equal_distinct = [c1, same_amount];
        let contribution_request = GrossRequest {
            contributions: &equal_distinct,
            ..contribution_request
        };
        let reply = prepare_gross(&contribution_request);
        let GrossOutcome::Prepared(patch) = reply.outcome() else {
            panic!("prepared")
        };
        assert_eq!(patch.entries().next().unwrap().1.as_bytes(), &[11]);
        let overflow = std::panic::catch_unwind(|| {
            crate::storage::reserve_exact(&mut Vec::<u64>::new(), usize::MAX);
        });
        assert_eq!(
            overflow.unwrap_err().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );
        let overflow = std::panic::catch_unwind(|| {
            crate::storage::reserve(&mut Vec::<u64>::new(), usize::MAX);
        });
        assert_eq!(
            overflow.unwrap_err().downcast_ref::<&str>(),
            Some(&"unable to allocate more memory")
        );

        // (´inv:oracleanswers:grounds´)
        let other_basis = AssumedFixtureBasis::assume(BlockHash::from_bytes([2; 32]), &claims);
        let wrong = GrossReply {
            basis: &other_basis,
            outcome: GrossOutcome::Prepared(GrossPatch {
                entries: Vec::new(),
                included_totals: Vec::new(),
            }),
        };
        assert!(!same_basis(&wrong, &request));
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
                        GrossPatch {
                            entries: Vec::new(),
                            included_totals: Vec::new(),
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
        let asset = BurnTarget::from_bytes(core::array::from_fn(|i| i as u8));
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
            let answer = prepare_gross(&request);
            let GrossOutcome::Prepared(patch) = answer.outcome() else {
                panic!("prepared")
            };
            let records: Vec<_> = patch
                .entries()
                .map(|(target, total)| RecordRef::Gross { target, total })
                .collect();
            let changes: Vec<_> = records
                .iter()
                .copied()
                .map(|final_value| FinalRecordChange {
                    predecessor: PriorRecord::Absent,
                    final_value,
                })
                .collect();
            let request = FinalRecordsRequest {
                basis: &basis,
                changes: &changes,
                included_totals: &[],
                catalogue: &[],
                publications: &[],
            };
            let mut output = Vec::new();
            assert_eq!(
                write_final_records(&request, &mut output).outcome(),
                FinalRecordsOutcome::Framed {
                    count: 1,
                    written: 59
                }
            );
            assert_eq!(output[0], 0);
            assert_eq!(&output[9..41], asset.as_bytes());
            assert_eq!(
                &output[41..],
                &[0, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 0, 1, 9]
            );
            results.push(output);
            // (´verif:fframe:integration´) The movement total is framed separately.
            let included_records: Vec<_> = patch
                .included_totals()
                .map(|(target, total)| RecordRef::IncludedTotal { target, total })
                .collect();
            let supplied = FinalRecordsRequest {
                included_totals: &included_records,
                ..request
            };
            let mut combined = Vec::new();
            assert_eq!(
                write_final_records(&supplied, &mut combined).outcome(),
                FinalRecordsOutcome::Framed {
                    count: 2,
                    written: 118,
                }
            );
            assert_eq!((combined[0], combined[59]), (0, 6));
            assert_eq!(&combined[68..100], asset.as_bytes());
        }
        assert_eq!(results[0], results[1]);
        let duplicate = [a, a];
        let request = GrossRequest {
            basis: &basis,
            priors: &prior,
            contributions: &duplicate,
        };
        assert!(
            matches!(prepare_gross(&request).outcome(), GrossOutcome::Refused(GrossRefused::DuplicateOutput(s)) if *s == first)
        );
    }
}
