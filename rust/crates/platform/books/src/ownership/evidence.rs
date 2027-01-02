//! Evidence of who owned each Book. The original owners are kept, and a set of owners that matches only in number is
//! refused.

use std::collections::BTreeMap;

use crate::errors::BookError;

/// Check migrated owners against the originals, Book by Book.
pub fn check(
    original: &BTreeMap<String, String>,
    migrated: &BTreeMap<String, String>,
) -> Result<(), BookError> {
    let crossed: Vec<&String> = original
        .iter()
        .filter(|(book, owner)| migrated.get(*book) != Some(owner))
        .map(|(book, _)| book)
        .collect();
    if crossed.is_empty() && original.len() == migrated.len() {
        Ok(())
    } else {
        Err(BookError::Conflict(format!(
            "Owners do not match for {} Book(s).",
            crossed.len().max(1)
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_owners_with_equal_counts_are_refused() {
        let original: BTreeMap<String, String> =
            [("a".into(), "rudo".into()), ("b".into(), "tariro".into())].into();
        let crossed: BTreeMap<String, String> =
            [("a".into(), "tariro".into()), ("b".into(), "rudo".into())].into();
        assert!(check(&original, &crossed).is_err());
        assert!(check(&original, &original).is_ok());
    }
}
