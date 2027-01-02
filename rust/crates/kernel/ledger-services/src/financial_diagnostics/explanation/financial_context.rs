//! The amounts, currency and days behind a finding, stated before any explanation.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub amount: Money,
    pub currency: String,
    pub effective: String,
    pub recorded: String,
}
