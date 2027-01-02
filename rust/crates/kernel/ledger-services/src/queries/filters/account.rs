//! Lines on the accounts named, by number.

use crate::queries::result::Row;

pub fn keeps(accounts: &[String], row: &Row) -> bool {
    accounts.contains(&row.account)
}
