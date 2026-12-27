//! What one register has that another has not.

use crate::registry::CurrencyRegistry;

/// Currencies by identity, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeSet {
    pub added: Vec<String>,
    /// Known before and told differently now.
    pub revised: Vec<String>,
    pub lost: Vec<String>,
    /// The other lists that differ, such as "signs".
    pub lists: Vec<&'static str>,
}

impl ChangeSet {
    pub fn between(before: &CurrencyRegistry, after: &CurrencyRegistry) -> Self {
        let mut found = Self::default();
        for one in after.definitions() {
            match before.by_identity(one.currency()) {
                None => found.added.push(one.currency().to_string()),
                Some(old) if old != one => found.revised.push(one.currency().to_string()),
                Some(_) => {}
            }
        }
        for one in before.definitions() {
            if after.by_identity(one.currency()).is_none() {
                found.lost.push(one.currency().to_string());
            }
        }
        found.lists = [
            (
                "changes of money",
                before.redenominations() != after.redenominations(),
            ),
            ("uses", before.own_usages() != after.own_usages()),
            ("unions", before.unions() != after.unions()),
            ("issuers", before.issuances() != after.issuances()),
            (
                "notes and coins",
                before.denominations() != after.denominations(),
            ),
            (
                "cash steps",
                before.cash_increments() != after.cash_increments(),
            ),
            ("exchanges", before.redemptions() != after.redemptions()),
            ("signs", before.symbols() != after.symbols()),
            ("names", before.localised_names() != after.localised_names()),
            (
                "other names",
                before.alternative_names() != after.alternative_names(),
            ),
            (
                "digital forms",
                before.digital_forms() != after.digital_forms(),
            ),
        ]
        .into_iter()
        .filter_map(|(list, differs)| differs.then_some(list))
        .collect();
        found
    }
}
