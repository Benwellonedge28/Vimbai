//! Gross profit: approved net cost of sales subtracted from net sales in the same currency and basis. An unknown cost is
//! not zero.

use super::super::super::Figure;

pub fn gross_profit(
    net_sales: &Figure,
    net_cost: &Figure,
    sales_currency: &str,
    cost_currency: &str,
) -> Result<Figure, String> {
    if sales_currency != cost_currency {
        return Err(format!(
            "Sales are in {sales_currency} and cost in {cost_currency}."
        ));
    }
    Ok(net_sales.minus(net_cost))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_cost_is_not_zero() {
        assert_eq!(
            gross_profit(&Figure::money("85"), &Figure::money("30"), "USD", "USD").unwrap(),
            Figure::money("55")
        );
        assert!(gross_profit(
            &Figure::money("85"),
            &Figure::Unknown("stock cost".into()),
            "USD",
            "USD"
        )
        .unwrap()
        .qualified()
        .is_none());
        assert!(gross_profit(&Figure::money("85"), &Figure::money("30"), "USD", "EUR").is_err());
    }
}
