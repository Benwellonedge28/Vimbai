//! Whether a container holds everything its manifest names. A part that is named and absent makes it incomplete; the
//! missing parts are listed.

use std::collections::BTreeSet;

pub fn missing(named: &BTreeSet<String>, present: &BTreeSet<String>) -> Vec<String> {
    named.difference(present).cloned().collect()
}

pub fn complete(named: &BTreeSet<String>, present: &BTreeSet<String>) -> bool {
    !named.is_empty() && missing(named, present).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_named_absent_part_is_listed() {
        let named: BTreeSet<String> = ["ledger".into(), "settings".into()].into();
        let present: BTreeSet<String> = ["ledger".into()].into();
        assert_eq!(missing(&named, &present), ["settings"]);
        assert!(!complete(&named, &present));
        assert!(!complete(&BTreeSet::new(), &BTreeSet::new()));
    }
}
