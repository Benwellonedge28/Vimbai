//! Book policy: a Book's explicit, governed override on top of the organisation's versioned defaults. No Book name is ever
//! written into the code.

use std::collections::BTreeMap;

pub fn for_book<'a>(
    overrides: &'a BTreeMap<String, String>,
    defaults: &'a str,
    book: &str,
) -> &'a str {
    overrides.get(book).map_or(defaults, String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_come_from_data() {
        let overrides = BTreeMap::from([("book-7".to_string(), "weighted average".to_string())]);
        assert_eq!(for_book(&overrides, "fifo", "book-7"), "weighted average");
        assert_eq!(for_book(&overrides, "fifo", "book-8"), "fifo");
    }
}
