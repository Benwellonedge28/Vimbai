//! Indirect costs: eligible shared amounts are collected once, keeping the policy basis for later absorption. An amount not
//! yet allocated is not zero.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub fn collect(
    seen: &mut BTreeSet<String>,
    pool: &mut Money,
    source: &str,
    amount: &Money,
) -> bool {
    if !seen.insert(source.to_owned()) {
        return false;
    }
    *pool = pool.plus(amount);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_source_is_collected_once() {
        let mut seen = BTreeSet::new();
        let mut pool = Money::zero();
        assert!(collect(
            &mut seen,
            &mut pool,
            "je-1",
            &Money::parse("10").unwrap()
        ));
        assert!(!collect(
            &mut seen,
            &mut pool,
            "je-1",
            &Money::parse("10").unwrap()
        ));
        assert_eq!(pool, Money::parse("10").unwrap());
    }
}
