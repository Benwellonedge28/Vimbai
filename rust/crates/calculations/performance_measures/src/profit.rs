//! Profit and margin, from revenue and costs.

use serde::{Deserialize, Serialize};

use vimbai_common::money::{every_place, two_places};
use vimbai_common::Money;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProfitCalculation {
    #[serde(serialize_with = "every_place")]
    pub revenue: Money,
    #[serde(serialize_with = "every_place")]
    pub total_costs: Money,
    #[serde(serialize_with = "every_place")]
    pub profit: Money,
    #[serde(serialize_with = "two_places")]
    pub profit_margin: Money,
}

/// Profit and margin. A non-positive revenue reports a zero margin rather than
/// dividing by it.
pub fn calculate(revenue: Money, total_costs: Money) -> ProfitCalculation {
    let profit = revenue.minus(&total_costs);
    let margin = if revenue > Money::zero() {
        profit.ratio_pct(&revenue, 2)
    } else {
        Money::zero()
    };
    ProfitCalculation {
        revenue,
        total_costs,
        profit,
        profit_margin: margin,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CashFlowProfit {
    #[serde(serialize_with = "every_place")]
    pub cash_inflows: Money,
    #[serde(serialize_with = "every_place")]
    pub cash_outflows: Money,
    #[serde(serialize_with = "every_place")]
    pub net_cash_flow: Money,
    pub note: String,
}

/// Net cash movement, carrying the service's own warning that cash is not profit.
pub fn from_cash_flow(cash_inflows: Money, cash_outflows: Money) -> CashFlowProfit {
    CashFlowProfit {
        net_cash_flow: cash_inflows.minus(&cash_outflows),
        cash_inflows,
        cash_outflows,
        note: "This represents accounting profit (not cash profit)".to_string(),
    }
}

/// Mean of the years supplied; an empty list is zero, not an error.
pub fn average_profit(annual_profits: &[Money]) -> Money {
    let years = Money::from_i64(annual_profits.len().max(1) as i64);
    Money::sum(annual_profits).over(&years)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AverageAccountingProfit {
    #[serde(serialize_with = "every_place")]
    pub total_revenues: Money,
    #[serde(serialize_with = "every_place")]
    pub total_costs: Money,
    pub years: i32,
    #[serde(serialize_with = "two_places")]
    pub average_annual_profit: Money,
}

/// Average accounting profit over a period, with the margin on the same basis.
pub fn average_accounting_profit(
    total_revenues: Money,
    total_costs: Money,
    years: i32,
) -> Option<AverageAccountingProfit> {
    if years <= 0 {
        return None;
    }
    let annual = total_revenues
        .minus(&total_costs)
        .over(&Money::from_i64(i64::from(years)));
    Some(AverageAccountingProfit {
        total_revenues,
        total_costs,
        years,
        average_annual_profit: annual,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NetProfitAfterTax {
    #[serde(serialize_with = "every_place")]
    pub revenue: Money,
    #[serde(serialize_with = "every_place")]
    pub costs: Money,
    #[serde(serialize_with = "every_place")]
    pub gross_profit: Money,
    pub tax_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_amount: Money,
    #[serde(serialize_with = "every_place")]
    pub net_profit_after_tax: Money,
}

/// Net profit after tax. A non-positive rate charges nothing rather than crediting a refund.
/// The tax is rounded to the cent first, so that profit and tax add up to what they came from.
pub fn net_profit_after_tax(revenue: Money, costs: Money, tax_rate: Money) -> NetProfitAfterTax {
    let gross = revenue.minus(&costs);
    let tax = if tax_rate > Money::zero() {
        gross.times(&tax_rate).over(&Money::from_i64(100)).round(2)
    } else {
        Money::zero()
    };
    NetProfitAfterTax {
        revenue,
        costs,
        net_profit_after_tax: gross.minus(&tax),
        gross_profit: gross,
        tax_rate,
        tax_amount: tax,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectProfit {
    #[serde(serialize_with = "every_place")]
    pub revenue: Money,
    #[serde(serialize_with = "every_place")]
    pub costs: Money,
    #[serde(serialize_with = "every_place")]
    pub profit: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProfitComparison {
    pub project_a: ProjectProfit,
    pub project_b: ProjectProfit,
    #[serde(serialize_with = "every_place")]
    pub difference: Money,
    pub recommendation: String,
}

/// Two projects side by side. A tie recommends neither, and says so.
pub fn compare_profits(
    project_a_revenue: Money,
    project_a_costs: Money,
    project_b_revenue: Money,
    project_b_costs: Money,
) -> ProfitComparison {
    let profit_a = project_a_revenue.minus(&project_a_costs);
    let profit_b = project_b_revenue.minus(&project_b_costs);
    let recommendation = if profit_a > profit_b {
        "Project A"
    } else if profit_b > profit_a {
        "Project B"
    } else {
        "Equal"
    };
    ProfitComparison {
        difference: profit_a.minus(&profit_b),
        project_a: ProjectProfit {
            revenue: project_a_revenue,
            costs: project_a_costs,
            profit: profit_a,
        },
        project_b: ProjectProfit {
            revenue: project_b_revenue,
            costs: project_b_costs,
            profit: profit_b,
        },
        recommendation: recommendation.to_string(),
    }
}
