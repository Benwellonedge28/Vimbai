//! A container missing parts. What is there is listed and what is missing is named; it is incomplete, not smaller.

use std::collections::BTreeSet;

use crate::container::integrity::completeness;

pub fn assess(named: &BTreeSet<String>, present: &BTreeSet<String>) -> (bool, Vec<String>) {
    (
        completeness::complete(named, present),
        completeness::missing(named, present),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_parts_are_named() {
        let named: BTreeSet<String> = ["ledger".into(), "documents".into()].into();
        let (complete, missing) = assess(&named, &["ledger".to_string()].into());
        assert!(!complete);
        assert_eq!(missing, ["documents"]);
    }
}
