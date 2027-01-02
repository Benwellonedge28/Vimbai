//! Two rows in different currencies. Both are kept; converting one is a separate step with its own rate, never done here.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyMismatch {
    pub left: String,
    pub right: String,
}

pub fn of(left: &str, right: &str) -> Option<CurrencyMismatch> {
    (left != right).then(|| CurrencyMismatch {
        left: left.to_owned(),
        right: right.to_owned(),
    })
}
