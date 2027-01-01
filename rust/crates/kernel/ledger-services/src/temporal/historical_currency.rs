//! An amount in the money it was recorded in, and, apart from it, any value in another money with the rate and its date. Today's
//! rate is never used for a past figure without saying so.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtTheTime {
    pub currency: String,
    pub amount: Money,
    pub valued: Option<(String, Money, String)>,
}
