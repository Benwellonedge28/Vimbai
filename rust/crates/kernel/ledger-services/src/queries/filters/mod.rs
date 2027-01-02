//! The filters a query may use, each matching a stable field of a line. Free text is not matched.

pub mod account;
pub mod classification;
pub mod currency;
pub mod date;
pub mod dimension;
pub mod journal;
pub mod source;
pub mod transaction;

use crate::queries::result::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    Accounts(Vec<String>),
    Currencies(Vec<String>),
    Dates { from: String, until: String },
    Entries(Vec<String>),
    Sources(Vec<String>),
    Transactions(Vec<String>),
}

impl Filter {
    pub fn tag(&self) -> u8 {
        match self {
            Filter::Accounts(_) => 0,
            Filter::Currencies(_) => 1,
            Filter::Dates { .. } => 2,
            Filter::Entries(_) => 3,
            Filter::Sources(_) => 4,
            Filter::Transactions(_) => 5,
        }
    }

    pub fn keeps(&self, row: &Row) -> bool {
        match self {
            Filter::Accounts(accounts) => account::keeps(accounts, row),
            Filter::Currencies(currencies) => currency::keeps(currencies, row),
            Filter::Dates { from, until } => date::keeps(from, until, row),
            Filter::Entries(entries) => journal::keeps(entries, row),
            Filter::Sources(sources) => source::keeps(sources, row),
            Filter::Transactions(transactions) => transaction::keeps(transactions, row),
        }
    }

    /// A filter from its word and values; a word not known is refused.
    pub fn of(word: &str, values: Vec<String>) -> Option<Self> {
        Some(match word {
            "account" => Filter::Accounts(values),
            "currency" => Filter::Currencies(values),
            "entry" => Filter::Entries(values),
            "source" => Filter::Sources(values),
            "transaction" => Filter::Transactions(values),
            _ => return None,
        })
    }
}
