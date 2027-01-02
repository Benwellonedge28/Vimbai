//! Totals in each currency recorded, with any value in another currency kept beside, rate and all.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::queries::aggregation::exact_totals::by_currency;
use crate::queries::Row;

pub fn totals(rows: &[Row]) -> BTreeMap<String, (Money, Money)> {
    by_currency(rows)
}
