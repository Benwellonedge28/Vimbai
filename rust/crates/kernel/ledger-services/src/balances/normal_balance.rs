//! The side an account's balance reads positive on, from the account's own record in the chart, never from its name.

use crate::account_reference::descriptor::AccountDescriptor;
use crate::account_reference::normal_balance::{side_of, Side};

pub fn debit_normal(account: &AccountDescriptor) -> Option<bool> {
    match side_of(account) {
        Side::Debit => Some(true),
        Side::Credit => Some(false),
        Side::Unknown => None,
    }
}
