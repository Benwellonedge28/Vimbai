//! Preflight complete signature batches before calling cryptographic providers.

use std::num::NonZeroUsize;

use super::budgets::ByteBudget;

pub(crate) fn allows_batch(
    inputs: impl ExactSizeIterator<Item = (usize, usize)>,
    operations: NonZeroUsize,
    envelope_limit: NonZeroUsize,
    total: NonZeroUsize,
) -> bool {
    if inputs.len() == 0 || inputs.len() > operations.get() {
        return false;
    }
    inputs
        .into_iter()
        .try_fold(total.get(), |remaining, (envelope, key)| {
            if envelope == 0 || key == 0 || !ByteBudget::new(envelope_limit).contains(envelope) {
                return None;
            }
            remaining.checked_sub(envelope)?.checked_sub(key)
        })
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_batches_charge_keys_and_envelopes() {
        let limit = |value| NonZeroUsize::new(value).unwrap();
        assert!(allows_batch(
            [(6, 2), (6, 2)].into_iter(),
            limit(2),
            limit(6),
            limit(16)
        ));
        assert!(!allows_batch(
            [(6, 2), (6, 2)].into_iter(),
            limit(2),
            limit(6),
            limit(15)
        ));
        assert!(!allows_batch(
            [(6, 2), (7, 1)].into_iter(),
            limit(2),
            limit(6),
            limit(16)
        ));
    }
}
