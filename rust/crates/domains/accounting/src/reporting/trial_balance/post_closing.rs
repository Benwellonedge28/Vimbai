//! The post-closing trial balance: only after the close is qualified, and only at the close's own cut, are the closed
//! temporary balances left out.

use super::{build, Entry, TrialBalance, Variant};

pub fn post_closing(
    book: &str,
    cutoff: &str,
    close_qualified_at: Option<&str>,
    entries: &[Entry],
    required: &[&str],
) -> Result<TrialBalance, String> {
    match close_qualified_at {
        Some(at) if at == cutoff => Ok(build(
            Variant::PostClosing,
            book,
            cutoff,
            entries,
            |_| true,
            required,
        )),
        Some(at) => Err(format!("The close was qualified at {at}, not at {cutoff}.")),
        None => Err("The close has not been qualified.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::entry;
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn closing_entries_empty_the_temporary_accounts_only_after_a_qualified_close() {
        let mut close = entry("close-1", "revenue", "retained_earnings", "100");
        close.closing = true;
        let entries = vec![entry("je-1", "cash", "revenue", "100"), close];
        assert!(post_closing("book-b", "2027-12-31", None, &entries, &[]).is_err());
        let balance = post_closing(
            "book-b",
            "2027-12-31",
            Some("2027-12-31"),
            &entries,
            &["close-1"],
        )
        .unwrap();
        assert_eq!(
            balance.balances[&("revenue".to_string(), "USD".to_string())],
            Money::zero()
        );
    }
}
