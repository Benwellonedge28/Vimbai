//! A committed record is known by the store's own reference to it. A validated intent, however complete, is not a committed record.

#[derive(Debug, PartialEq, Eq)]
pub enum Known<'a> {
    Committed(&'a str),
    OnlyValidated,
}

pub fn committed<'a>(store_reference: Option<&'a str>) -> Known<'a> {
    store_reference.map_or(Known::OnlyValidated, Known::Committed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_the_stores_reference_an_entry_is_only_validated() {
        assert_eq!(committed(None), Known::OnlyValidated);
        assert_eq!(committed(Some("row-41")), Known::Committed("row-41"));
    }
}
