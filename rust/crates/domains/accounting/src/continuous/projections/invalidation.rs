//! Invalidation: a change in a dependency's revision reaches the Book and period keys it affects, and leaves unrelated
//! verified data alone.

use std::collections::BTreeMap;

pub fn invalidate(keys: &mut BTreeMap<(String, String), bool>, book: &str, periods: &[&str]) {
    for ((key_book, period), valid) in keys.iter_mut() {
        if key_book == book && periods.contains(&period.as_str()) {
            *valid = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_affected_keys_are_cleared() {
        let mut keys = BTreeMap::from([
            (("book-b".to_string(), "2027-01".to_string()), true),
            (("book-b".to_string(), "2026-12".to_string()), true),
            (("book-c".to_string(), "2027-01".to_string()), true),
        ]);
        invalidate(&mut keys, "book-b", &["2027-01"]);
        assert_eq!(keys.values().filter(|valid| **valid).count(), 2);
    }
}
