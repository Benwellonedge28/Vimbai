//! Net movement per month, by the entries' own days.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::queries::result::Row;

pub fn by_month(rows: &[Row]) -> BTreeMap<(String, String), Money> {
    let mut found: BTreeMap<(String, String), Money> = BTreeMap::new();
    for row in rows {
        let month: String = row.day.chars().take(7).collect();
        let held = found
            .entry((month, row.currency.clone()))
            .or_insert_with(Money::zero);
        *held = held.plus(&row.net());
    }
    found
}
