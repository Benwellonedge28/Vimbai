//! Classifying an expense: the category and account come from the effective chart revision and the purpose. A label's text
//! is never the account.

use std::collections::BTreeMap;

pub fn account<'a>(
    chart: &'a BTreeMap<(&str, u32), &str>,
    purpose: &str,
    revision: u32,
    _label: &str,
) -> Result<&'a str, String> {
    chart
        .get(&(purpose, revision))
        .copied()
        .ok_or_else(|| format!("Chart revision {revision} has no account for {purpose}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purpose_and_revision_decide_the_account() {
        let chart = BTreeMap::from([(("travel", 3), "acc-610")]);
        assert_eq!(account(&chart, "travel", 3, "Uber").unwrap(), "acc-610");
        assert!(account(&chart, "travel", 4, "Uber").is_err());
    }
}
