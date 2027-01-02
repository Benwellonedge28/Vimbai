//! Creating a full backup. While a required component is unavailable it cannot be called complete.

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub fn create(
    required: &[&str],
    available: &BTreeMap<String, Vec<u8>>,
    source_generation: u64,
) -> Value {
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|component| !available.contains_key(*component))
        .collect();
    json!({
        "source_generation": source_generation,
        "covered": required.iter().filter(|component| available.contains_key(**component)).collect::<Vec<_>>(),
        "missing": missing,
        "complete": missing.is_empty() && !required.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_required_component_keeps_it_incomplete() {
        let available: BTreeMap<String, Vec<u8>> = [("ledger".to_string(), b"l".to_vec())].into();
        assert_eq!(
            create(&["ledger", "documents"], &available, 3)["complete"],
            json!(false)
        );
        assert_eq!(create(&["ledger"], &available, 3)["complete"], json!(true));
    }
}
