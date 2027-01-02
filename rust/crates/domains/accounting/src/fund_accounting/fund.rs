//! A fund: a stable identity bound to its Book, the restriction edition in force and the party who governs it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fund {
    pub id: String,
    pub book: String,
    pub restriction_edition: Option<u32>,
    pub governed_by: String,
}

pub fn bind(
    id: &str,
    book: &str,
    restriction_edition: Option<u32>,
    governed_by: Option<&str>,
) -> Result<Fund, String> {
    Ok(Fund {
        id: id.into(),
        book: book.into(),
        restriction_edition,
        governed_by: governed_by
            .ok_or("A fund needs its governing owner.")?
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fund_names_who_governs_it() {
        assert!(bind("fund-1", "book-b", Some(2), None).is_err());
        assert_eq!(
            bind("fund-1", "book-b", Some(2), Some("trustees"))
                .unwrap()
                .restriction_edition,
            Some(2)
        );
    }
}
