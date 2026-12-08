//! Fallible reservation for content-sized evaluator storage (´req:oborder:allocation´).

#[cfg(test)]
thread_local! {
    static FAIL_AFTER: core::cell::Cell<Option<usize>> = const { core::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn fail_after(count: Option<usize>) {
    FAIL_AFTER.with(|state| state.set(count));
}

fn checked_layout<T>(destination: &[T], additional: usize) {
    // (´req:oborder:allocation´) Check the complete represented extent before reserving.
    let required = destination
        .len()
        .checked_add(additional)
        .unwrap_or_else(|| panic!("unable to allocate more memory"));
    if required
        .checked_mul(core::mem::size_of::<T>())
        .is_none_or(|bytes| bytes > isize::MAX as usize)
    {
        panic!("unable to allocate more memory");
    }
}

fn injected_failure() -> bool {
    #[cfg(test)]
    let injected = FAIL_AFTER.with(|state| match state.get() {
        Some(0) => true,
        Some(remaining) => {
            state.set(Some(remaining - 1));
            false
        }
        None => false,
    });
    #[cfg(not(test))]
    let injected = false;
    injected
}

pub(crate) fn reserve_exact<T>(destination: &mut Vec<T>, additional: usize) {
    checked_layout(destination, additional);
    let result = if injected_failure() {
        Err(())
    } else {
        destination.try_reserve_exact(additional).map_err(|_| ())
    };
    result.unwrap_or_else(|_| panic!("unable to allocate more memory"));
}

pub(crate) fn reserve<T>(destination: &mut Vec<T>, additional: usize) {
    checked_layout(destination, additional);
    let result = if injected_failure() {
        Err(())
    } else {
        destination.try_reserve(additional).map_err(|_| ())
    };
    result.unwrap_or_else(|_| panic!("unable to allocate more memory"));
}

pub(crate) fn copy_slice<T: Copy>(source: &[T]) -> Vec<T> {
    let mut result = Vec::new();
    reserve_exact(&mut result, source.len());
    result.extend_from_slice(source);
    result
}
