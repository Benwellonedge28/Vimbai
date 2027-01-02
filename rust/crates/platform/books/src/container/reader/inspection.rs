//! Inspecting an opened container without extracting it: its Book, type, cut, components and segment sizes.

use serde_json::{json, Value};

use super::opening::Opened;
use crate::container::format::{identifier, profile};

pub fn summary(opened: &Opened<'_>) -> Value {
    json!({
        "container_id": identifier::container_id(opened.manifest_bytes),
        "book_id": opened.manifest.book.book.as_str(),
        "type": profile::write(&opened.manifest.book.classification),
        "through_sequence": opened.manifest.book.through_sequence,
        "components": opened.manifest.components.iter().map(|one| one.id.clone()).collect::<Vec<_>>(),
        "segments": opened.manifest.segments.iter().map(|one| json!({"id": one.id, "length": one.length})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::reader::opening::open;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn inspection_shows_what_is_inside() {
        let (_, bytes) = sample_container();
        let summary = summary(&open(&bytes).unwrap());
        assert_eq!(summary["book_id"], json!("b"));
        assert_eq!(summary["segments"][0]["id"], json!("ledger.records"));
    }
}
