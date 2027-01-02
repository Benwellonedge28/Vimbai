//! Reconciling payables: the supplier detail against the control account's qualified effects, link by link. Equal grand
//! totals cannot close invoices whose links do not match.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn mismatched(detail: &BTreeMap<&str, Money>, control: &BTreeMap<&str, Money>) -> Vec<String> {
    let mut keys: Vec<&str> = detail.keys().chain(control.keys()).copied().collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .filter(|key| detail.get(key) != control.get(key))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_agree_but_links_do_not() {
        let money = |text: &str| Money::parse(text).unwrap();
        let detail = BTreeMap::from([("bill-1", money("60")), ("bill-2", money("40"))]);
        let control = BTreeMap::from([("bill-1", money("40")), ("bill-2", money("60"))]);
        assert_eq!(
            mismatched(&detail, &control),
            vec!["bill-1".to_string(), "bill-2".to_string()]
        );
    }
}
