//! Checking the restored ledger with the ledger owner's evidence: the journal runs without gaps to the cut and the
//! owner certified it. Nothing is posted again to check it.

use serde_json::Value;

use crate::verification::ledger_evidence;

pub fn valid(rows: &[Value], through_sequence: i64, owner_certified: bool) -> bool {
    owner_certified && ledger_evidence::check(rows, through_sequence).passed
}

/// Whether validating re-posts anything. It never does.
pub fn reposts() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_uncertified_ledger_is_not_valid() {
        let rows = [json!({"sequence": 1})];
        assert!(valid(&rows, 1, true));
        assert!(!valid(&rows, 1, false));
        assert!(!reposts());
    }
}
