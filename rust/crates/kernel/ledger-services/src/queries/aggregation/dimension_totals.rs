//! Totals by dimension value, unassigned its own bucket.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::projections::dimension_projection::DimensionValue;

pub fn totals(values: &[(DimensionValue, Money)]) -> BTreeMap<DimensionValue, Money> {
    let mut found: BTreeMap<DimensionValue, Money> = BTreeMap::new();
    for (value, amount) in values {
        let held = found.entry(value.clone()).or_insert_with(Money::zero);
        *held = held.plus(amount);
    }
    found
}
