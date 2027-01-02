//! Operation identity: an operation key is bound to its exact scope, logical effect and effective interval. Reusing a key
//! with different input is a conflict, not a new correction.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Keyed {
    New,
    Same,
    Conflict,
}

pub fn check(keys: &mut BTreeMap<String, String>, key: &str, binding: &str) -> Keyed {
    match keys.get(key) {
        None => {
            keys.insert(key.to_owned(), binding.to_owned());
            Keyed::New
        }
        Some(held) if held == binding => Keyed::Same,
        Some(_) => Keyed::Conflict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reused_key_with_new_input_conflicts() {
        let mut keys = BTreeMap::new();
        assert_eq!(
            check(&mut keys, "op-1", "book-b|accrual|2027-01"),
            Keyed::New
        );
        assert_eq!(
            check(&mut keys, "op-1", "book-b|accrual|2027-01"),
            Keyed::Same
        );
        assert_eq!(
            check(&mut keys, "op-1", "book-b|accrual|2027-02"),
            Keyed::Conflict
        );
    }
}
