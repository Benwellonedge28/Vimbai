//! The chart's tree at one edition: which account sits under which. Totals rolled up through the tree are only as good as the edition
//! they were rolled through, so it is named with them.

use std::collections::BTreeMap;

use crate::account_reference::descriptor::AccountDescriptor;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hierarchy {
    pub edition: u64,
    pub children: BTreeMap<String, Vec<String>>,
}

impl Hierarchy {
    pub fn of(edition: u64, accounts: &[AccountDescriptor]) -> Self {
        let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for account in accounts {
            if let Some(parent) = &account.parent {
                children
                    .entry(parent.clone())
                    .or_default()
                    .push(account.number.clone());
            }
        }
        for list in children.values_mut() {
            list.sort();
        }
        Self { edition, children }
    }

    /// Every account under `top`, however deep, in a stable order.
    pub fn below(&self, top: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut waiting = vec![top.to_owned()];
        while let Some(next) = waiting.pop() {
            for child in self.children.get(&next).into_iter().flatten() {
                if !found.contains(child) {
                    found.push(child.clone());
                    waiting.push(child.clone());
                }
            }
        }
        found.sort();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn everything_under_an_account_is_found_at_any_depth() {
        let accounts: Vec<AccountDescriptor> = [
            ("1000", ""),
            ("1010", "1000"),
            ("1011", "1010"),
            ("2000", ""),
        ]
        .iter()
        .map(|(number, parent)| {
            AccountDescriptor::of(
                &json!({"account_number": number, "parent_account_number": parent}),
            )
        })
        .collect();
        let tree = Hierarchy::of(4, &accounts);
        assert_eq!(tree.below("1000"), vec!["1010", "1011"]);
        assert!(tree.below("2000").is_empty());
    }
}
