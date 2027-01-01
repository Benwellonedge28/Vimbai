//! Lines of the transactions named, by the transaction id the entry carries.

use crate::queries::result::Row;

pub fn keeps(transactions: &[String], row: &Row) -> bool {
    row.transaction
        .as_ref()
        .is_some_and(|held| transactions.contains(held))
}
