//! The references a Book keeps to its policies, one per category. A Book points at a policy by the owner's id and
//! edition; it keeps no copy of the policy's text to go stale.

use std::collections::BTreeMap;

use super::{Category, PolicyRecord};
use crate::contracts::Binding;

/// The policy each category points at, for the Book and edition asked, where one is in effect.
pub fn references(records: &[PolicyRecord], asked: &Binding) -> BTreeMap<Category, (String, u32)> {
    let mut chosen: BTreeMap<Category, (String, u32)> = BTreeMap::new();
    for record in records.iter().filter(|record| record.in_effect(asked)) {
        let newer = chosen
            .get(&record.category)
            .is_none_or(|(_, edition)| record.edition > *edition);
        if newer {
            chosen.insert(record.category, (record.policy.clone(), record.edition));
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn the_latest_applied_edition_is_referenced() {
        let one = record(Category::Retention, Stage::Applied, true);
        let two = PolicyRecord {
            edition: 2,
            policy: "seven-years".into(),
            ..one.clone()
        };
        let refs = references(&[one.clone(), two], &one.binding);
        assert_eq!(refs[&Category::Retention], ("seven-years".to_string(), 2));
    }
}
