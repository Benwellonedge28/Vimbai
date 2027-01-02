//! Balances by a dimension a line carries, such as a department, with the lines that carry none kept as their own group rather than
//! spread across the others.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub const UNALLOCATED: &str = "(none)";

pub fn by_dimension(lines: &[(Option<&str>, Money)]) -> BTreeMap<String, Money> {
    let mut totals: BTreeMap<String, Money> = BTreeMap::new();
    for (dimension, amount) in lines {
        let key = dimension.unwrap_or(UNALLOCATED).to_owned();
        let held = totals.entry(key).or_insert_with(Money::zero);
        *held = held.plus(amount);
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_with_no_department_are_their_own_group() {
        let m = |text: &str| Money::parse(text).unwrap();
        let totals = by_dimension(&[
            (Some("shop"), m("5")),
            (None, m("2")),
            (Some("shop"), m("1")),
        ]);
        assert_eq!(totals["shop"], m("6"));
        assert_eq!(totals[UNALLOCATED], m("2"));
    }
}
