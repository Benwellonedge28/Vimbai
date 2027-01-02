//! The report of a selective restore: what was asked for and, component by component, what happened.

use serde_json::{json, Value};

pub fn report(requested: &[&str], outcomes: &[(&str, bool)]) -> Value {
    json!({
        "kind": "selective",
        "requested": requested,
        "outcomes": outcomes.iter().map(|(component, ok)| json!({"component": component, "restored": ok})).collect::<Vec<_>>(),
        "book_recovered": false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selective_restore_is_never_a_recovered_book() {
        assert_eq!(
            report(&["documents"], &[("documents", true)])["book_recovered"],
            json!(false)
        );
    }
}
