//! Debits and credits added exactly within one currency. Rows in another currency are totalled apart.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::queries::result::Row;

pub fn by_currency(rows: &[Row]) -> BTreeMap<String, (Money, Money)> {
    let mut found: BTreeMap<String, (Money, Money)> = BTreeMap::new();
    for row in rows {
        let (debits, credits) = found
            .entry(row.currency.clone())
            .or_insert_with(|| (Money::zero(), Money::zero()));
        *debits = debits.plus(&row.debit);
        *credits = credits.plus(&row.credit);
    }
    found
}
