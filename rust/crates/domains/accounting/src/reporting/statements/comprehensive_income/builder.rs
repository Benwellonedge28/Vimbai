//! Building comprehensive income: profit or loss plus other comprehensive income, where an amount reclassified from one
//! to the other is counted once.

use vimbai_common::Money;

pub struct Comprehensive {
    pub profit: Money,
    pub other: Money,
    pub total: Money,
}

/// `reclassified` moved out of other comprehensive income into profit or loss during the period.
pub fn build(
    profit_before_reclassification: &Money,
    other_before_reclassification: &Money,
    reclassified: &Money,
) -> Comprehensive {
    let profit = profit_before_reclassification.plus(reclassified);
    let other = other_before_reclassification.minus(reclassified);
    let total = profit.plus(&other);
    Comprehensive {
        profit,
        other,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reclassification_is_not_counted_twice() {
        let money = |text: &str| Money::parse(text).unwrap();
        let result = build(&money("75"), &money("20"), &money("5"));
        assert_eq!(result.profit, money("80"));
        assert_eq!(result.other, money("15"));
        assert_eq!(result.total, money("95"));
    }
}
