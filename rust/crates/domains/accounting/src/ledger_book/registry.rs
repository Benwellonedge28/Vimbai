//! The journal registry: registered journal policies and what each can do. An unsupported journal type is refused; it is
//! never sent to some unrelated default journal.

use std::collections::BTreeMap;

pub fn journal_for<'a>(registry: &'a BTreeMap<&str, &str>, kind: &str) -> Result<&'a str, String> {
    registry
        .get(kind)
        .copied()
        .ok_or_else(|| format!("No journal is registered for {kind}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsupported_type_is_refused() {
        let registry =
            BTreeMap::from([("sale", "sales_journal"), ("purchase", "purchases_journal")]);
        assert_eq!(journal_for(&registry, "sale").unwrap(), "sales_journal");
        assert!(journal_for(&registry, "barter").is_err());
    }
}
