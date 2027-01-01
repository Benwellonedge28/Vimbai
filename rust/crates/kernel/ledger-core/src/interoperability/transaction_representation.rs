//! A transaction written out for another system keeps three things apart: what was asked, the entry it made, and the store's receipt. A
//! missing receipt is written as missing.

use serde_json::{json, Value};

pub fn represent(operation: &str, entry: Option<&str>, receipt: Option<&str>) -> Value {
    json!({ "request": { "operation": operation }, "effect": entry, "receipt": receipt })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_effect_without_a_receipt_keeps_its_receipt_empty() {
        let out = represent("op", Some("e1"), None);
        assert_eq!(out["effect"], "e1");
        assert!(out["receipt"].is_null());
        assert_eq!(out["request"]["operation"], "op");
    }
}
