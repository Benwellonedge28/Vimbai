//! A batch is checked against the list it declared. A member that did not arrive is named; the batch is never quietly made smaller to fit
//! what came.

use std::collections::BTreeSet;

pub fn missing_members(declared: &BTreeSet<String>, arrived: &BTreeSet<String>) -> Vec<String> {
    declared.difference(arrived).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_that_did_not_arrive_is_named() {
        let declared = BTreeSet::from(["e1".to_owned(), "e2".to_owned()]);
        assert_eq!(
            missing_members(&declared, &BTreeSet::from(["e1".to_owned()])),
            vec!["e2".to_owned()]
        );
        assert!(missing_members(&declared, &declared).is_empty());
    }
}
