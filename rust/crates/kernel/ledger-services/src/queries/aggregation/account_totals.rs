//! Each account's net movement in each currency over the rows given.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::queries::result::Row;

pub fn by_account(rows: &[Row]) -> BTreeMap<(String, String), Money> {
    let mut found: BTreeMap<(String, String), Money> = BTreeMap::new();
    for row in rows {
        let held = found
            .entry((row.account.clone(), row.currency.clone()))
            .or_insert_with(Money::zero);
        *held = held.plus(&row.net());
    }
    found
}
