#![forbid(unsafe_code)]
//! Generic budgeted-vs-actual variance, ported from variance-service
//! `/calculate` and `/sales-variance`.

use serde::{Deserialize, Serialize};
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VarianceKind {
    /// Budgeted - Actual (positive = under budget = favourable)
    Cost,
    /// Actual - Budgeted (positive = over revenue = favourable)
    Revenue,
}

/// Generic variance (variance-service `/calculate`).
pub fn cost_variance(budgeted: &Money, actual: &Money, kind: VarianceKind) -> Money {
    match kind {
        VarianceKind::Cost => budgeted.minus(actual),
        VarianceKind::Revenue => actual.minus(budgeted),
    }
}

/// The words the answers use. Nothing at all counts as adverse.
fn favourable_or_adverse(variance: &Money) -> &'static str {
    if *variance > Money::zero() {
        "Favorable"
    } else {
        "Adverse"
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SalesVarianceOutput {
    pub standard_price: Money,
    pub actual_price: Money,
    pub standard_quantity: Money,
    pub actual_quantity: Money,
    #[serde(serialize_with = "two_places")]
    pub standard_revenue: Money,
    #[serde(serialize_with = "two_places")]
    pub actual_revenue: Money,
    #[serde(serialize_with = "two_places")]
    pub total_sales_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub price_variance: Money,
    #[serde(serialize_with = "two_places")]
    pub volume_variance: Money,
    pub price_variance_type: &'static str,
    pub volume_variance_type: &'static str,
}

/// Simple sales variance (variance-service `/sales-variance`).
pub fn revenue_variance(
    standard_price: Money,
    actual_price: Money,
    standard_quantity: Money,
    actual_quantity: Money,
) -> SalesVarianceOutput {
    let standard_revenue = standard_price.times(&standard_quantity);
    let actual_revenue = actual_price.times(&actual_quantity);
    let price_variance = actual_price.minus(&standard_price).times(&actual_quantity);
    let volume_variance = actual_quantity
        .minus(&standard_quantity)
        .times(&standard_price);

    SalesVarianceOutput {
        total_sales_variance: actual_revenue.minus(&standard_revenue),
        price_variance_type: favourable_or_adverse(&price_variance),
        volume_variance_type: favourable_or_adverse(&volume_variance),
        standard_price,
        actual_price,
        standard_quantity,
        actual_quantity,
        standard_revenue,
        actual_revenue,
        price_variance,
        volume_variance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn cost_variance_signs() {
        assert_eq!(
            cost_variance(&m("100"), &m("90"), VarianceKind::Cost),
            m("10")
        );
        assert_eq!(
            cost_variance(&m("100"), &m("110"), VarianceKind::Cost),
            m("-10")
        );
        assert_eq!(
            cost_variance(&m("100"), &m("120"), VarianceKind::Revenue),
            m("20")
        );
    }

    #[test]
    fn sales_variance_matches_python() {
        // SP=10 AP=12 SQ=50 AQ=60: std_rev=500, actual=720, total=220
        // price=(12-10)*60=120; volume=(60-50)*10=100
        let out = revenue_variance(m("10"), m("12"), m("50"), m("60"));
        assert_eq!(out.total_sales_variance, m("220"));
        assert_eq!(out.price_variance, m("120"));
        assert_eq!(out.volume_variance, m("100"));
        assert_eq!(out.price_variance_type, "Favorable");
    }
}
