//! An index segment: where each record id sits in a records segment, so a reader can fetch one record without reading
//! them all. An index is a help; the records stay the truth.

use std::collections::BTreeMap;

use serde_json::Value;

/// Record id to its line number in the records segment.
pub fn build(rows: &[Value]) -> BTreeMap<String, usize> {
    rows.iter()
        .enumerate()
        .filter_map(|(line, row)| {
            row.get("id")
                .and_then(Value::as_str)
                .map(|id| (id.to_owned(), line))
        })
        .collect()
}

/// Whether the index agrees with the records it points at.
pub fn agrees(index: &BTreeMap<String, usize>, rows: &[Value]) -> bool {
    index.len() == rows.iter().filter(|row| row.get("id").is_some()).count()
        && index.iter().all(|(id, line)| {
            rows.get(*line)
                .and_then(|row| row.get("id"))
                .and_then(Value::as_str)
                == Some(id)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_stale_index_is_caught() {
        let rows = vec![json!({"id": "a"}), json!({"id": "b"})];
        let index = build(&rows);
        assert_eq!(index["b"], 1);
        assert!(agrees(&index, &rows));
        assert!(!agrees(&index, &[json!({"id": "b"}), json!({"id": "a"})]));
    }
}
