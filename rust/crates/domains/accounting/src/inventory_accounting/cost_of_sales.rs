//! Cost of sales: from issue and cost layers accepted on their own, and the recognition condition. An unknown cost is not
//! zero.

use vimbai_common::Money;

pub fn cost_of_sales(
    issue_accepted: bool,
    layer_cost: Option<&Money>,
    revenue_recognised: bool,
) -> Option<Money> {
    (issue_accepted && revenue_recognised).then_some(())?;
    layer_cost.cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_cost_is_not_zero() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(cost_of_sales(true, None, true), None);
        assert_eq!(
            cost_of_sales(true, Some(&money("20")), true),
            Some(money("20"))
        );
        assert_eq!(cost_of_sales(false, Some(&money("20")), true), None);
    }
}
