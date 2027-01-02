//! Reading a Book exported before containers existed: the plain JSON export older apps wrote. It is read as it is, its
//! tier kept exactly, and never taken for a verified container.

use serde_json::Value;

use crate::compatibility::legacy_book;
use crate::errors::BookError;
use crate::foundation::book::Book;

pub fn read(export: &[u8]) -> Result<(Book, bool), BookError> {
    let value: Value = serde_json::from_slice(export).map_err(|error| {
        BookError::InvalidDescriptor(format!("The export is not readable: {error}."))
    })?;
    let book = legacy_book::read(value.get("book").unwrap_or(&value))?;
    // an older export carries no digests, so nothing in it is verified
    Ok((book, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_export_is_read_unverified() {
        let (book, verified) =
            read(br#"{"book":{"id":"b","tier":"group","owner_user_id":"u"}}"#).unwrap();
        assert_eq!(book.legacy_tier(), Some("group"));
        assert!(!verified);
        assert!(read(b"not json").is_err());
    }
}
