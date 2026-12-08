//! Public warrant check retained for lineage construction (´sig:lccharge:warrant´).

use super::port::LineageProducerPort;
use elements_oracle::border::{WarrantAnswer, WarrantRequest, check_realization_use};

pub fn check_lineage_warrant<'r, 'a, N: LineageProducerPort>(
    request: &'r WarrantRequest<'a, N>,
    adapter: &mut N,
) -> WarrantAnswer<'r, 'a, N> {
    check_realization_use(request, adapter)
}
