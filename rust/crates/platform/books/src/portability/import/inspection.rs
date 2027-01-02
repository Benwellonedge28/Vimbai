//! Inspecting a package before import: what it carries and which components this version cannot use. Inspecting
//! changes no Book.

use serde_json::{json, Value};

use crate::container::reader::opening;
use crate::errors::BookError;

pub fn inspect(container: &[u8], supported: &[&str]) -> Result<Value, BookError> {
    let opened = opening::open(container)?;
    let unsupported: Vec<&str> = opened
        .manifest
        .components
        .iter()
        .map(|one| one.id.as_str())
        .filter(|id| !supported.contains(id))
        .collect();
    Ok(
        json!({"book_id": opened.manifest.book.book.as_str(), "components": opened.manifest.components.len(), "unsupported": unsupported}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn inspection_lists_what_cannot_be_used() {
        let (_, bytes) = sample_container();
        assert_eq!(
            inspect(&bytes, &[]).unwrap()["unsupported"],
            json!(["ledger"])
        );
        assert_eq!(
            inspect(&bytes, &["ledger"]).unwrap()["unsupported"],
            json!([])
        );
    }
}
