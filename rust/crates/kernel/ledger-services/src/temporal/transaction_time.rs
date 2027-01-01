//! A transaction's times: when it was tried, when it was committed, and the business day it is for, each its own.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionTimes {
    pub attempted: String,
    pub committed: Option<String>,
    pub effective: String,
}
