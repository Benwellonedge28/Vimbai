//! Account resolution: the stable account a class lands on, inside the chart pinned for the Book's scope. An account is
//! never found by its name.

use std::collections::BTreeMap;

pub struct PinnedChart {
    pub edition: String,
    /// Class to stable account code, and the scopes each account is open to.
    pub accounts: BTreeMap<String, (String, Vec<String>)>,
}

impl PinnedChart {
    pub fn resolve(&self, class: &str, scope: &str) -> Result<String, String> {
        let (code, scopes) = self
            .accounts
            .get(class)
            .ok_or_else(|| format!("Chart {} has no account for {class}.", self.edition))?;
        if !scopes.iter().any(|open| scope.starts_with(open.as_str())) {
            return Err(format!("Account {code} is not open to {scope}."));
        }
        Ok(code.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_uses_the_class_and_scope_not_the_name() {
        let chart = PinnedChart {
            edition: "c1".into(),
            accounts: BTreeMap::from([("income".into(), ("4000".into(), vec!["book-b".into()]))]),
        };
        assert_eq!(chart.resolve("income", "book-b/shop").unwrap(), "4000");
        assert!(chart.resolve("income", "book-c").is_err());
        assert!(chart.resolve("Sales income", "book-b").is_err());
    }
}
