//! An account as it was described at an earlier edition of the chart, not relabelled with what it is called today. A report of last
//! year shows last year's name when it asks for one.

use serde_json::Value;

use crate::account_reference::descriptor::AccountDescriptor;

/// The account's descriptor at `edition`, from the editions of its record a history holds, newest last.
pub fn at_edition(history: &[Value], edition: &str) -> Option<AccountDescriptor> {
    history
        .iter()
        .map(AccountDescriptor::of)
        .filter(|one| one.edition.as_str() <= edition)
        .max_by(|one, two| one.edition.cmp(&two.edition))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn last_years_name_is_kept_for_last_years_edition() {
        let history = [
            json!({"account_number": "4000", "name": "Sales", "updated_at": "2025-01-01"}),
            json!({"account_number": "4000", "name": "Turnover", "updated_at": "2026-05-01"}),
        ];
        assert_eq!(at_edition(&history, "2025-12-31").unwrap().name, "Sales");
        assert_eq!(at_edition(&history, "2026-12-31").unwrap().name, "Turnover");
        assert!(at_edition(&history, "2024-01-01").is_none());
    }
}
