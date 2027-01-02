//! Net profit: revenue, costs and expenses are kept separately with coverage declared. With revenue of USD 85, confirmed
//! expenses of USD 10 and cost of sales unknown, USD 75 is not shown as verified profit.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Profit {
    Verified(Money),
    Incomplete {
        revenue: Money,
        expenses: Money,
        missing: Vec<String>,
    },
}

pub fn net(revenue: &Money, cost_of_sales: Option<&Money>, expenses: &Money) -> Profit {
    match cost_of_sales {
        Some(cost) => Profit::Verified(revenue.minus(cost).minus(expenses)),
        None => Profit::Incomplete {
            revenue: revenue.clone(),
            expenses: expenses.clone(),
            missing: vec!["cost of sales".into()],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_cost_of_sales_is_not_seventy_five_of_profit() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(matches!(
            net(&money("85"), None, &money("10")),
            Profit::Incomplete { .. }
        ));
        assert_eq!(
            net(&money("85"), Some(&money("40")), &money("10")),
            Profit::Verified(money("35"))
        );
    }
}
