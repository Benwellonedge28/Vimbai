//! Reconciling after a recovery: which operations finished, which resumed, and which still need a person.

use serde_json::{json, Value};

use super::Interrupted;

pub fn reconcile(operations: &[Interrupted]) -> Value {
    let finished: Vec<&str> = operations
        .iter()
        .filter(|one| one.finished())
        .map(|one| one.operation.as_str())
        .collect();
    let open: Vec<&str> = operations
        .iter()
        .filter(|one| !one.finished())
        .map(|one| one.operation.as_str())
        .collect();
    json!({"finished": finished, "still_open": open})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recovery::interrupted_export::found;

    #[test]
    fn open_operations_are_listed() {
        let shown = reconcile(&[found("a", 3, 3), found("b", 1, 3)]);
        assert_eq!(shown["still_open"], json!(["b"]));
    }
}
