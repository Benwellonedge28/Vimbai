//! Checks before a Book is created: its type is known and unambiguous. A stored Book with a type this engine cannot
//! support is still kept and shown for inspection, never dropped or rewritten.

use serde_json::Value;

use crate::errors::BookError;
use crate::types::extension::{self, Known};

/// Refuse a protected create whose descriptor is missing, unknown or names two types at once.
pub fn for_create(book_type: Option<&str>, aliases_named: &[&str]) -> Result<(), BookError> {
    let Some(id) = book_type.filter(|one| !one.trim().is_empty()) else {
        return Err(BookError::InvalidDescriptor(
            "A Book being created names its type.".into(),
        ));
    };
    if let Known::Unsupported(id) = extension::classify(id) {
        return Err(BookError::ProfileUnknown(format!(
            "{id} is not a Book type this engine knows."
        )));
    }
    if aliases_named.iter().any(|alias| *alias != id) {
        return Err(BookError::LegacyMappingAmbiguous(
            "The request names more than one Book type.".into(),
        ));
    }
    Ok(())
}

/// How a stored Book's type reads to this engine, for inspection: known, or unsupported but kept.
pub fn for_inspection(record: &Value) -> Known {
    extension::classify(
        record
            .get("book_type")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;
    use serde_json::json;

    #[test]
    fn a_create_needs_one_known_type_and_an_unsupported_record_is_still_readable() {
        let hustle = BookTypeId::Hustle.id();
        assert!(for_create(Some(hustle), &[hustle]).is_ok());
        assert!(for_create(None, &[]).is_err());
        assert!(for_create(Some("vimbai.book.farm"), &[]).is_err());
        assert!(for_create(Some(hustle), &[BookTypeId::Company.id()]).is_err());
        assert_eq!(
            for_inspection(&json!({"book_type": "vimbai.book.farm"})),
            Known::Unsupported("vimbai.book.farm".into())
        );
    }
}
