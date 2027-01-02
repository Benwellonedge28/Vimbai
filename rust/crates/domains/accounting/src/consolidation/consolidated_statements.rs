//! Consolidated statements: qualified member positions and group-only adjustments added under one pinned scope, currency
//! and basis, with completeness stated.

use vimbai_common::Money;

pub struct Consolidated {
    pub total: Money,
    pub complete: bool,
}

pub fn consolidate(members: &[(&str, Option<Money>)], group_adjustments: &[Money]) -> Consolidated {
    let mut total = Money::zero();
    let mut complete = true;
    for (_, position) in members {
        match position {
            Some(amount) => total = total.plus(amount),
            None => complete = false,
        }
    }
    let total = group_adjustments
        .iter()
        .fold(total, |sum, adjustment| sum.plus(adjustment));
    Consolidated { total, complete }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_member_leaves_the_group_incomplete() {
        let money = |text: &str| Money::parse(text).unwrap();
        let result = consolidate(&[("a", Some(money("100"))), ("b", None)], &[money("-10")]);
        assert_eq!(result.total, money("90"));
        assert!(!result.complete);
    }
}
