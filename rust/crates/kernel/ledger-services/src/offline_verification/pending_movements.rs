//! Work made offline and not yet posted, each with the id it was made under.

use vimbai_common::Money;

use crate::offline_verification::confirmation_status::Confirmation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub operation: String,
    pub account: String,
    pub currency: String,
    pub amount: Money,
    pub status: Confirmation,
}
