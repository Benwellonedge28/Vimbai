//! A projection's rows keyed by account number and chart edition, whatever the account is called now.

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountKey {
    pub account: String,
    pub chart_edition: u64,
}
