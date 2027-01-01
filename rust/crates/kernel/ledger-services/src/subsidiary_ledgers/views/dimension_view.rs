//! Members grouped by a dimension their records carry, with those that carry none kept as their own group.

use std::collections::BTreeMap;

use crate::balances::dimension_balance::UNALLOCATED;

pub fn grouped<'a>(members: &[(&'a str, Option<&'a str>)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (member, dimension) in members {
        groups
            .entry(dimension.unwrap_or(UNALLOCATED))
            .or_default()
            .push(member);
    }
    groups
}
