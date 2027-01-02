//! The coordinator routes work by Book and by kind of accounting effect. It makes no accounting decision itself; each
//! owning feature does.

use std::collections::BTreeMap;

pub fn route<'a>(
    owners: &'a BTreeMap<&str, &str>,
    book: &str,
    family: &str,
) -> Result<(String, &'a str), String> {
    owners
        .get(family)
        .map(|owner| (book.to_owned(), *owner))
        .ok_or_else(|| format!("No feature owns {family} effects."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_goes_to_its_owner() {
        let owners = BTreeMap::from([("depreciation", "assets"), ("accrual", "accruals")]);
        assert_eq!(
            route(&owners, "book-b", "accrual").unwrap(),
            ("book-b".to_string(), "accruals")
        );
        assert!(route(&owners, "book-b", "magic").is_err());
    }
}
