//! Operating flows: classified by the approved policy for the exact operating scope, not by a bank's generic category.

use std::collections::BTreeMap;

use super::Activity;

pub fn classify(
    policy: &BTreeMap<&str, Activity>,
    flow_kind: &str,
    _bank_category: &str,
) -> Option<Activity> {
    policy.get(flow_kind).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_decides_not_the_bank_label() {
        let policy = BTreeMap::from([
            ("interest_paid", Activity::Financing),
            ("supplier_payment", Activity::Operating),
        ]);
        assert_eq!(
            classify(&policy, "interest_paid", "operating expenses"),
            Some(Activity::Financing)
        );
        assert_eq!(classify(&policy, "mystery", "operating expenses"), None);
    }
}
