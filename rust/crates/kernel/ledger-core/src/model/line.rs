//! One line of an entry: an account, a debit or a credit, its currency and its dimensions.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::identifiers::{AccountId, LineId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: LineId,
    pub account: AccountId,
    pub debit: Money,
    pub credit: Money,
    pub currency: String,
    /// None is different from an empty description.
    pub description: Option<String>,
    /// Each dimension by its key, such as a department, with its value. A key holds one value.
    pub dimensions: BTreeMap<String, String>,
}

impl Line {
    /// The same line with debit and credit swapped: what a reversal must hold.
    pub fn mirrored(&self) -> (AccountId, String, Money, Money, &BTreeMap<String, String>) {
        (
            self.account.clone(),
            self.currency.clone(),
            self.credit.clone(),
            self.debit.clone(),
            &self.dimensions,
        )
    }
}
