//! The subsidiary journal registry: purpose maps to handler by identifier and revision. The name of whoever is asking never
//! picks the handler.

use std::collections::BTreeMap;

pub fn handler<'a>(
    registry: &'a BTreeMap<(&str, u32), &str>,
    purpose: &str,
    revision: u32,
    _consumer: &str,
) -> Result<&'a str, String> {
    registry
        .get(&(purpose, revision))
        .copied()
        .ok_or_else(|| format!("No handler is approved for {purpose} at revision {revision}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_consumer_does_not_choose() {
        let registry = BTreeMap::from([(("sales", 2), "sales_journal")]);
        assert_eq!(
            handler(&registry, "sales", 2, "pos-app").unwrap(),
            "sales_journal"
        );
        assert!(handler(&registry, "sales", 3, "pos-app").is_err());
    }
}
