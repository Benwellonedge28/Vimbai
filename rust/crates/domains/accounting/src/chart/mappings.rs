//! Account mappings, each in a namespace for its purpose: consolidation, external charts, financial statements and tax.
//! Whoever reads a mapping cannot change the chart through it.

pub mod consolidation;
pub mod external_chart;
pub mod financial_statements;
pub mod tax;

use std::collections::BTreeMap;

pub fn lookup<'a>(
    namespaces: &'a BTreeMap<(&str, &str), &str>,
    purpose: &str,
    account: &str,
) -> Option<&'a str> {
    namespaces.get(&(purpose, account)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mapping_is_per_purpose() {
        let namespaces = BTreeMap::from([
            (("tax", "acc-1"), "box 6"),
            (("statements", "acc-1"), "revenue"),
        ]);
        assert_eq!(lookup(&namespaces, "tax", "acc-1"), Some("box 6"));
        assert_eq!(lookup(&namespaces, "group", "acc-1"), None);
    }
}
