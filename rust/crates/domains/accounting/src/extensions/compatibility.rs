//! Compatibility of provider schemas: an old schema is converted to the current one only when every field that carries
//! meaning survives. If a meaningful field would be lost, activation fails.

use std::collections::BTreeMap;

pub fn convert(
    old: &BTreeMap<String, String>,
    renames: &BTreeMap<&str, &str>,
    current_fields: &[&str],
    meaningful: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let mut converted = BTreeMap::new();
    for (field, value) in old {
        let target = renames
            .get(field.as_str())
            .copied()
            .unwrap_or(field.as_str());
        if current_fields.contains(&target) {
            converted.insert(target.to_owned(), value.clone());
        } else if meaningful.contains(&field.as_str()) {
            return Err(format!("{field} would be lost in conversion."));
        }
    }
    Ok(converted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn losing_a_meaningful_field_fails() {
        let old = BTreeMap::from([
            ("amt".to_string(), "5".to_string()),
            ("note".to_string(), "x".to_string()),
        ]);
        let renames = BTreeMap::from([("amt", "amount")]);
        let converted = convert(&old, &renames, &["amount"], &["amt"]).unwrap();
        assert_eq!(converted.get("amount").map(String::as_str), Some("5"));
        assert!(convert(&old, &BTreeMap::new(), &["amount"], &["amt"]).is_err());
    }
}
