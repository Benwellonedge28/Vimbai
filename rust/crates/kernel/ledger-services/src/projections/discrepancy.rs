//! Where a projection and the journal disagree: the accounts and the amounts on each side. The journal is not repaired from it.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn differences(
    kept: &BTreeMap<(String, String), Money>,
    worked: &BTreeMap<(String, String), Money>,
) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = kept
        .keys()
        .chain(worked.keys())
        .filter(|key| {
            kept.get(*key).cloned().unwrap_or_else(Money::zero)
                != worked.get(*key).cloned().unwrap_or_else(Money::zero)
        })
        .cloned()
        .collect();
    found.sort();
    found.dedup();
    found
}
