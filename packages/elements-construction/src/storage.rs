//! Fallible reservation for construction-owned buffers (´req:wcstorage:helper´).

#[cfg(test)]
thread_local! {
    static FAIL_AFTER: core::cell::Cell<Option<usize>> = const { core::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn fail_after(count: Option<usize>) {
    FAIL_AFTER.with(|state| state.set(count));
}

#[cfg(test)]
pub(crate) struct FailureScope(Option<usize>);

#[cfg(test)]
impl FailureScope {
    pub(crate) fn new(count: Option<usize>) -> Self {
        let previous = FAIL_AFTER.with(|state| state.replace(count));
        Self(previous)
    }
}

#[cfg(test)]
impl Drop for FailureScope {
    fn drop(&mut self) {
        fail_after(self.0);
    }
}

fn checked_layout<T>(length: usize, additional: usize) {
    let Some(total) = length.checked_add(additional) else {
        panic!("unable to allocate more memory");
    };
    if total
        .checked_mul(core::mem::size_of::<T>())
        .is_none_or(|bytes| bytes > isize::MAX as usize)
    {
        panic!("unable to allocate more memory");
    }
}

#[cfg(test)]
fn injected_failure() -> bool {
    FAIL_AFTER.with(|state| match state.get() {
        Some(0) => true,
        Some(remaining) => {
            state.set(Some(remaining - 1));
            false
        }
        None => false,
    })
}

#[cfg(not(test))]
fn injected_failure() -> bool {
    false
}

pub(crate) fn reserve_exact<T>(destination: &mut Vec<T>, additional: usize) {
    checked_layout::<T>(destination.len(), additional);
    if injected_failure() || destination.try_reserve_exact(additional).is_err() {
        panic!("unable to allocate more memory");
    }
}

// Later construction-owned buffers can have unknown append lengths (´req:wcstorage:helper´).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "reserved for unknown construction-owned appends")
)]
pub(crate) fn reserve<T>(destination: &mut Vec<T>, additional: usize) {
    checked_layout::<T>(destination.len(), additional);
    if injected_failure() || destination.try_reserve(additional).is_err() {
        panic!("unable to allocate more memory");
    }
}

#[cfg(test)]
mod tests {
    use super::{reserve, reserve_exact};

    #[test]
    /// ´test:unit:unrepresentable-layout´
    fn unrepresentable_layout() {
        let mut bytes = Vec::<u8>::new();
        for route in [reserve_exact::<u8>, reserve::<u8>] {
            let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                route(&mut bytes, usize::MAX);
            }));
            let message = failure.expect_err("unrepresentable layout must panic");
            let text = message
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| message.downcast_ref::<String>().map(String::as_str));
            assert_eq!(text, Some("unable to allocate more memory"));
        }
    }
}
