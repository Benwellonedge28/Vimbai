//! Trial balances: unadjusted, adjusted and after closing, each with its own identifier and evidence filter, so one is
//! never mistaken for another. A trial balance that balances is complete only when every required entry is in it.

pub mod adjusted;
pub mod post_closing;
pub mod reconciliation;
pub mod unadjusted;

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Unadjusted,
    Adjusted,
    PostClosing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub book: String,
    pub posted_on: String,
    pub adjustment: bool,
    pub closing: bool,
    pub lines: Vec<(String, String, Money, Money)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialBalance {
    pub variant: Variant,
    pub book: String,
    pub cutoff: String,
    pub balances: BTreeMap<(String, String), Money>,
    pub entries: Vec<String>,
    pub complete: bool,
}

/// Build a trial balance from the entries a variant admits, then mark it complete only if every required entry is in.
pub fn build(
    variant: Variant,
    book: &str,
    cutoff: &str,
    entries: &[Entry],
    admit: impl Fn(&Entry) -> bool,
    required: &[&str],
) -> TrialBalance {
    let mut balances: BTreeMap<(String, String), Money> = BTreeMap::new();
    let mut included = Vec::new();
    for entry in entries
        .iter()
        .filter(|entry| entry.book == book && entry.posted_on.as_str() <= cutoff && admit(entry))
    {
        for (account, currency, debit, credit) in &entry.lines {
            let slot = balances
                .entry((account.clone(), currency.clone()))
                .or_insert_with(Money::zero);
            *slot = slot.plus(debit).minus(credit);
        }
        included.push(entry.id.clone());
    }
    let complete = required
        .iter()
        .all(|id| included.iter().any(|held| held == id));
    TrialBalance {
        variant,
        book: book.into(),
        cutoff: cutoff.into(),
        balances,
        entries: included,
        complete,
    }
}

#[cfg(test)]
pub(crate) fn entry(id: &str, debit_account: &str, credit_account: &str, amount: &str) -> Entry {
    let amount = Money::parse(amount).unwrap();
    Entry {
        id: id.into(),
        book: "book-b".into(),
        posted_on: "2027-01-15".into(),
        adjustment: false,
        closing: false,
        lines: vec![
            (
                debit_account.into(),
                "USD".into(),
                amount.clone(),
                Money::zero(),
            ),
            (credit_account.into(), "USD".into(), Money::zero(), amount),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_balanced_trial_balances_and_only_one_is_complete() {
        let entries = vec![
            entry("je-1", "cash", "revenue", "80"),
            entry("je-2", "cash", "revenue", "20"),
        ];
        let all = build(
            Variant::Unadjusted,
            "book-b",
            "2027-01-31",
            &entries,
            |_| true,
            &["je-1", "je-2"],
        );
        let short = build(
            Variant::Unadjusted,
            "book-b",
            "2027-01-31",
            &entries[..1],
            |_| true,
            &["je-1", "je-2"],
        );
        assert!(all.complete);
        assert!(!short.complete);
    }
}
