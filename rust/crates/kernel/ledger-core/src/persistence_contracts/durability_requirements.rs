//! What a store must promise before its receipt counts: the entry and all its lines written together and kept across a restart. A
//! receipt from a store that does not promise both is not a durable receipt.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorePromise {
    pub atomic_entry_and_lines: bool,
    pub survives_restart: bool,
}

pub fn receipt_counts(promise: StorePromise) -> bool {
    promise.atomic_entry_and_lines && promise.survives_restart
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_that_may_lose_a_write_on_restart_gives_no_durable_receipt() {
        assert!(receipt_counts(StorePromise {
            atomic_entry_and_lines: true,
            survives_restart: true
        }));
        assert!(!receipt_counts(StorePromise {
            atomic_entry_and_lines: true,
            survives_restart: false
        }));
        assert!(!receipt_counts(StorePromise {
            atomic_entry_and_lines: false,
            survives_restart: true
        }));
    }
}
