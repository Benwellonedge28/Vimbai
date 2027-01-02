//! Recording a break. The same break sent twice, for the same source records and kind, is one break.

use crate::control_accounts::errors::record::BreakRecord;

/// The key a retry is matched on: the control account, the kind and the source records, in order.
pub fn key(control: &str, kind: &str, sources: &[&str]) -> String {
    let mut sources = sources.to_vec();
    sources.sort_unstable();
    format!("{control}|{kind}|{}", sources.join(","))
}

/// The break already recorded under this key, if there is one.
pub fn already<'a>(recorded: &'a [(String, BreakRecord)], key: &str) -> Option<&'a BreakRecord> {
    recorded
        .iter()
        .find(|(held, _)| held == key)
        .map(|(_, record)| record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_sources_in_another_order_are_the_same_break() {
        assert_eq!(
            key("1100", "posting_error", &["b", "a"]),
            key("1100", "posting_error", &["a", "b"])
        );
        assert_ne!(
            key("1100", "posting_error", &["a"]),
            key("1100", "missing_entry", &["a"])
        );
    }
}
