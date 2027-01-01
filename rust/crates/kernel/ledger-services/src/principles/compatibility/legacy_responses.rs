//! The answer older clients were given for a transaction the analyser did not recognise, kept exactly, and never read as a posting.

use serde_json::Value;

/// Whether an analyser answer is the "not recognised" form.
pub fn unrecognised(answer: &Value) -> bool {
    answer.get("suggested_entry").is_none() && answer.get("message").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_not_recognised_answer_is_kept_and_suggests_nothing() {
        let answer =
            crate::double_entry::analyze_transaction(&json!({"description": "gift of a goat"}))
                .unwrap();
        assert!(unrecognised(&answer));
    }
}
