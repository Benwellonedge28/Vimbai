//! A backup's integrity observation: the backup, its source edition and the verifier's answer, kept as returned.

use serde_json::{json, Value};

pub fn observation(backup: &str, source_edition: u32, verifier: Option<bool>) -> Value {
    json!({"backup": backup, "source_edition": source_edition, "verified": verifier})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_answer_stays_no_answer() {
        assert_eq!(observation("b1", 2, None)["verified"], Value::Null);
    }
}
