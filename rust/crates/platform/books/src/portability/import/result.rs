//! What an import came to: which segments landed, which did not, and whether that is all of them.

use serde_json::{json, Value};

pub fn result(landed: &[&str], failed: &[&str]) -> Value {
    json!({"landed": landed, "failed": failed, "complete": failed.is_empty() && !landed.is_empty()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_import_says_so() {
        assert_eq!(
            result(&["ledger"], &["documents"])["complete"],
            json!(false)
        );
        assert_eq!(result(&["ledger"], &[])["complete"], json!(true));
    }
}
