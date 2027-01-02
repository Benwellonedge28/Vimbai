//! A storage provider destination, by alias. The alias has to resolve to the configured destination edition and Book;
//! one that does not resolve is not quietly sent to another provider.

use std::collections::BTreeMap;

use crate::errors::BookError;

pub fn resolve<'a>(
    aliases: &'a BTreeMap<(String, String), (String, u32)>,
    book: &str,
    alias: &str,
    edition: u32,
) -> Result<&'a str, BookError> {
    match aliases.get(&(book.to_owned(), alias.to_owned())) {
        Some((provider, at)) if *at == edition => Ok(provider),
        Some(_) => Err(BookError::Conflict(format!(
            "{alias} points at another edition of this destination."
        ))),
        None => Err(BookError::InvalidDescriptor(format!(
            "{alias} is not a destination for this Book."
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unresolved_alias_is_refused() {
        let aliases: BTreeMap<(String, String), (String, u32)> =
            [(("b".into(), "cloud".into()), ("drive".into(), 2))].into();
        assert_eq!(resolve(&aliases, "b", "cloud", 2).unwrap(), "drive");
        assert!(resolve(&aliases, "b", "cloud", 1).is_err());
        assert!(resolve(&aliases, "c", "cloud", 2).is_err());
    }
}
