//! Organisation policy: the governed organisation edition is pinned, and a Book may have its own explicitly scoped
//! treatment.

pub fn applies<'a>(organisation: &'a str, book_override: Option<&'a str>) -> &'a str {
    book_override.unwrap_or(organisation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_override_is_explicit() {
        assert_eq!(applies("org-v3", None), "org-v3");
        assert_eq!(applies("org-v3", Some("book-b-v1")), "book-b-v1");
    }
}
