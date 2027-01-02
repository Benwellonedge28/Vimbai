//! Entries stamped before format 1 keep their old stamp: SHA-256 of the previous stamp's text followed by the entry's compact JSON with
//! sorted keys. This is kept exactly so old histories still verify; nothing new is stamped this way.

use crate::foundation::errors::LedgerError;
use crate::hash_chain::compute_entry_hash;

/// An entry is a JSON object; anything else is refused before hashing.
pub fn legacy_stamp(previous: &str, payload: &serde_json::Value) -> Result<String, LedgerError> {
    if !payload.is_object() {
        return Err(LedgerError::Unreadable {
            what: "an entry stamped before format 1",
            said: payload.to_string(),
        });
    }
    compute_entry_hash(previous, payload).map_err(|said| LedgerError::Unreadable {
        what: "an entry stamped before format 1",
        said,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_stamp_ignores_key_order_and_depends_on_the_one_before() {
        let a = serde_json::json!({"id": "e1", "amount": "5.000000"});
        let b = serde_json::json!({"amount": "5.000000", "id": "e1"});
        assert_eq!(
            legacy_stamp("GENESIS", &a).unwrap(),
            legacy_stamp("GENESIS", &b).unwrap()
        );
        assert_ne!(
            legacy_stamp("GENESIS", &a).unwrap(),
            legacy_stamp("other", &a).unwrap()
        );
        assert!(legacy_stamp("GENESIS", &serde_json::json!([1])).is_err());
    }
}
