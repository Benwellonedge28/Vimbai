//! Storage for a Book's records. A write is done only on a persistence receipt; "the store could not be reached" and
//! "the write committed" are different answers, and a create repeated with the same key is the same create.

use super::Outcome;

/// What the store said about a write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteAnswer {
    /// Committed, with the store's receipt.
    Committed { receipt: String },
    /// This key was already committed; the receipt is the first one.
    AlreadyCommitted { receipt: String },
}

pub trait StorageProvider {
    /// Write under `idempotency_key`. Stores that advertise idempotency answer a repeat with AlreadyCommitted.
    fn write(&mut self, idempotency_key: &str, bytes: &[u8]) -> Outcome<WriteAnswer>;
    fn advertises_idempotency(&self) -> bool;
}

/// The receipt for a write, or why there is none. An unavailable store is never read as committed.
pub fn receipt<P: StorageProvider + ?Sized>(
    provider: &mut P,
    key: &str,
    bytes: &[u8],
) -> Result<String, String> {
    match provider.write(key, bytes) {
        Outcome::Qualified(
            WriteAnswer::Committed { receipt } | WriteAnswer::AlreadyCommitted { receipt },
        ) => Ok(receipt),
        Outcome::Unavailable(why) => Err(format!("Not written: {why}")),
        Outcome::Unqualified(why) | Outcome::Unresolved(why) => {
            Err(format!("Not known to be written: {why}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Store(BTreeMap<String, String>);
    impl StorageProvider for Store {
        fn write(&mut self, key: &str, _: &[u8]) -> Outcome<WriteAnswer> {
            if let Some(receipt) = self.0.get(key) {
                return Outcome::Qualified(WriteAnswer::AlreadyCommitted {
                    receipt: receipt.clone(),
                });
            }
            let receipt = format!("r{}", self.0.len() + 1);
            self.0.insert(key.into(), receipt.clone());
            Outcome::Qualified(WriteAnswer::Committed { receipt })
        }
        fn advertises_idempotency(&self) -> bool {
            true
        }
    }

    struct Down;
    impl StorageProvider for Down {
        fn write(&mut self, _: &str, _: &[u8]) -> Outcome<WriteAnswer> {
            Outcome::Unavailable("store offline".into())
        }
        fn advertises_idempotency(&self) -> bool {
            false
        }
    }

    #[test]
    fn a_repeat_gets_the_first_receipt_and_an_outage_is_not_a_commit() {
        let mut store = Store::default();
        assert!(store.advertises_idempotency());
        assert_eq!(receipt(&mut store, "create-b", b"x"), Ok("r1".into()));
        assert_eq!(receipt(&mut store, "create-b", b"x"), Ok("r1".into()));
        assert!(receipt(&mut Down, "create-b", b"x")
            .unwrap_err()
            .starts_with("Not written"));
    }
}
