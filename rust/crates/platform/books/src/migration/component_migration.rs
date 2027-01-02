//! Migrating a component's data needs a stable mapping from old component ids to new. Matching counts without one is
//! unresolved.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComponentResult {
    Mapped(BTreeMap<String, String>),
    Unresolved(String),
}

pub fn migrate(old: &[&str], mapping: &BTreeMap<String, String>) -> ComponentResult {
    match old
        .iter()
        .find(|component| !mapping.contains_key(**component))
    {
        Some(missing) => ComponentResult::Unresolved(format!("{missing} has no stable mapping.")),
        None => ComponentResult::Mapped(
            old.iter()
                .map(|one| ((*one).to_owned(), mapping[*one].clone()))
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_component_without_a_mapping_is_unresolved() {
        let mapping: BTreeMap<String, String> = [("cashbook".into(), "ledger".into())].into();
        assert!(matches!(
            migrate(&["cashbook"], &mapping),
            ComponentResult::Mapped(_)
        ));
        assert!(matches!(
            migrate(&["cashbook", "stock"], &mapping),
            ComponentResult::Unresolved(_)
        ));
    }
}
