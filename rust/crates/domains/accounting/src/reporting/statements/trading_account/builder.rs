//! Building the trading account from qualified sales, returns and cost sources, showing where cost coverage is
//! incomplete.

use super::super::super::Figure;
use super::gross_profit::gross_profit;

pub struct Trading {
    pub net_sales: Figure,
    pub net_cost: Figure,
    pub gross_profit: Figure,
}

pub fn build(
    sales: Figure,
    returns: Figure,
    cost: Figure,
    currency: &str,
) -> Result<Trading, String> {
    let net_sales = sales.minus(&returns);
    let gross = gross_profit(&net_sales, &cost, currency, currency)?;
    Ok(Trading {
        net_sales,
        net_cost: cost,
        gross_profit: gross,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_reduce_sales_before_gross_profit() {
        let trading = build(
            Figure::money("100"),
            Figure::money("15"),
            Figure::money("30"),
            "USD",
        )
        .unwrap();
        assert_eq!(trading.net_sales, Figure::money("85"));
        assert_eq!(trading.gross_profit, Figure::money("55"));
    }
}
