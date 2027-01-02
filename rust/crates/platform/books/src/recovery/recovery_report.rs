//! The report after a recovery, for the person who asked: what was recovered, what is still open, and what was found
//! damaged.

use serde_json::{json, Value};

pub fn report(recovered: &[&str], still_open: &[&str], damaged: &[(String, u32)]) -> Value {
    json!({
        "recovered": recovered,
        "still_open": still_open,
        "damaged": damaged.iter().map(|(segment, chunk)| json!({"segment": segment, "chunk": chunk})).collect::<Vec<_>>(),
        "complete": still_open.is_empty() && damaged.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_means_the_recovery_is_not_complete() {
        assert_eq!(
            report(&["a"], &[], &[("ledger".into(), 1)])["complete"],
            json!(false)
        );
        assert_eq!(report(&["a"], &[], &[])["complete"], json!(true));
    }
}
