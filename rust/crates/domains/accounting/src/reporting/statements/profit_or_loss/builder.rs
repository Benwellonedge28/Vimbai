//! Building profit or loss: the verified components are shown, and the profit is qualified only when every mandatory
//! component is. Revenue of 85 and expenses of 10 with the stock cost unavailable do not make a qualified profit of 75.

use super::super::super::{Figure, Line};

pub struct ProfitOrLoss {
    pub lines: Vec<Line>,
    pub profit: Figure,
}

pub fn build(revenue: Line, cost_of_sales: Line, expenses: Line) -> ProfitOrLoss {
    let profit = revenue
        .figure
        .minus(&cost_of_sales.figure)
        .minus(&expenses.figure);
    ProfitOrLoss {
        lines: vec![revenue, cost_of_sales, expenses],
        profit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str, figure: Figure) -> Line {
        Line {
            name: name.into(),
            figure,
            sources: vec![format!("{name}-effects")],
        }
    }

    #[test]
    fn a_missing_cost_leaves_profit_incomplete() {
        let statement = build(
            line("Revenue", Figure::money("85")),
            line("Cost of sales", Figure::Unknown("stock issue cost".into())),
            line("Expenses", Figure::money("10")),
        );
        assert_eq!(statement.profit.qualified(), None);
        assert_eq!(statement.lines[0].figure, Figure::money("85"));
        let known = build(
            line("Revenue", Figure::money("85")),
            line("Cost of sales", Figure::money("0")),
            line("Expenses", Figure::money("10")),
        );
        assert_eq!(known.profit, Figure::money("75"));
    }
}
