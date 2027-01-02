//! The migration report: how many Books of each of the six profiles, and how many older Books are still unmapped, each
//! by its tier. Nothing is classified on the report's behalf.

use std::collections::BTreeMap;

use crate::foundation::book_type::BookTypeId;

pub fn report(types_or_tiers: &[&str]) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BookTypeId::ALL
        .iter()
        .map(|profile| (profile.id().to_owned(), 0))
        .collect();
    for value in types_or_tiers {
        let key = match BookTypeId::parse(value) {
            Ok(profile) => profile.id().to_owned(),
            Err(_) => format!("unmapped:{value}"),
        };
        *counts.entry(key).or_default() += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmapped_tiers_are_counted_apart() {
        let counts = report(&["vimbai.book.company", "business", "business"]);
        assert_eq!(counts["vimbai.book.company"], 1);
        assert_eq!(counts["unmapped:business"], 2);
        assert_eq!(counts["vimbai.book.personal"], 0);
    }
}
