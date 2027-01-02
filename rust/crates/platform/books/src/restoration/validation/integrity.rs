//! A restore's integrity record: the package it came from and the verifier's answer, kept apart from whether the
//! restore went ahead.

use serde_json::{json, Value};

pub fn record(package_sha256: &str, verifier: Option<bool>, restored: bool) -> Value {
    json!({"package_sha256": package_sha256, "verified": verifier, "restored": restored})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verification_and_restoration_are_separate() {
        let made = record("abc", None, true);
        assert_eq!(made["verified"], Value::Null);
        assert_eq!(made["restored"], json!(true));
    }
}
