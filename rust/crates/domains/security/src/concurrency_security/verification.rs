//! Match the returned effect to the journal independently re-read under the native fence.

use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

use super::conflict_evidence;

pub(super) fn same_effect(
    scope: &BookScope,
    reported: &Value,
    observed: &Value,
) -> Result<(), StoreError> {
    let id = field(reported, "id");
    let hash = field(reported, "entry_hash");
    if id.is_empty()
        || hash.is_empty()
        || field(reported, "book_id") != scope.book_id
        || field(observed, "book_id") != scope.book_id
        || field(observed, "id") != id
        || field(observed, "entry_hash") != hash
        || field(observed, "status") != "posted"
    {
        return Err(conflict_evidence::changed_commit());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_confirmation_cannot_report_another_effect_or_an_unposted_entry() {
        let scope = BookScope::new("owner", "one-book");
        let correct = json!({"id":"journal", "book_id":"one-book", "entry_hash":"receipt", "status":"posted"});
        assert!(same_effect(&scope, &correct, &correct).is_ok());
        for (field, value) in [
            ("id", "other"),
            ("entry_hash", "wrong"),
            ("book_id", "two-books"),
            ("status", "draft"),
        ] {
            let mut other = correct.clone();
            other[field] = json!(value);
            assert!(matches!(
                same_effect(&scope, &correct, &other),
                Err(StoreError::Conflict(_))
            ));
        }
    }
}
