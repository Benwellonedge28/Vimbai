#![forbid(unsafe_code)]
//! Master budget, ported from master-budget-service `/prepare`.
//! The budgeted balance sheet is a fixed placeholder in the Python
//! service and is preserved verbatim.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::money::two_places;
use vimbai_common::Money;

use crate::{figure, text};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterBudgetRequest {
    pub company_id: String,
    pub budget_year: String,
    pub expected_sales_units: Money,
    pub selling_price_per_unit: Money,
    pub expected_production_units: Money,
    pub direct_material_cost_per_unit: Money,
    pub direct_labour_cost_per_unit: Money,
    pub variable_overhead_rate: Money,
    pub fixed_overhead: Money,
    pub operating_expenses: Money,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetLine {
    pub units: Option<Money>,
    pub revenue: Option<Money>,
    pub units_to_produce: Option<Money>,
    pub opening_inventory: Option<Money>,
    pub closing_inventory: Option<Money>,
    pub cost_per_unit: Option<Money>,
    pub total_cost: Option<Money>,
    pub variable: Option<Money>,
    pub fixed: Option<Money>,
    pub total: Option<Money>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MasterBudgetResult {
    pub company_id: String,
    pub budget_year: String,
    pub sales_units: Money,
    #[serde(serialize_with = "two_places")]
    pub sales_revenue: Money,
    pub units_to_produce: Money,
    pub opening_inventory: Money,
    pub closing_inventory: Money,
    #[serde(serialize_with = "two_places")]
    pub materials_total: Money,
    #[serde(serialize_with = "two_places")]
    pub labour_total: Money,
    #[serde(serialize_with = "two_places")]
    pub overhead_variable: Money,
    #[serde(serialize_with = "two_places")]
    pub overhead_fixed: Money,
    #[serde(serialize_with = "two_places")]
    pub overhead_total: Money,
    #[serde(serialize_with = "two_places")]
    pub cost_of_goods_sold: Money,
    #[serde(serialize_with = "two_places")]
    pub gross_profit: Money,
    #[serde(serialize_with = "two_places")]
    pub operating_expenses: Money,
    #[serde(serialize_with = "two_places")]
    pub operating_profit: Money,
    #[serde(serialize_with = "two_places")]
    pub total_assets: Money,
    #[serde(serialize_with = "two_places")]
    pub total_equity: Money,
}

/// Master budget (master-budget-service `/prepare`).
/// `operating_profit = revenue - COGS - opex` where
/// `COGS = materials + labour + variable overhead + fixed overhead`.
pub fn prepare_master_budget(req: &MasterBudgetRequest) -> MasterBudgetResult {
    let made = |each: &Money| req.expected_production_units.times(each);
    let sales_revenue = req.expected_sales_units.times(&req.selling_price_per_unit);
    let materials_total = made(&req.direct_material_cost_per_unit);
    let labour_total = made(&req.direct_labour_cost_per_unit);
    let overhead_variable = made(&req.variable_overhead_rate);
    let overhead_total = overhead_variable.plus(&req.fixed_overhead);
    let cost_of_goods_sold = materials_total.plus(&labour_total).plus(&overhead_total);
    let gross_profit = sales_revenue.minus(&cost_of_goods_sold);
    MasterBudgetResult {
        company_id: req.company_id.clone(),
        budget_year: req.budget_year.clone(),
        sales_units: req.expected_sales_units.clone(),
        sales_revenue,
        units_to_produce: req.expected_production_units.clone(),
        // Fixed placeholders, verbatim from the Python service
        opening_inventory: Money::from_i64(1000),
        closing_inventory: Money::from_i64(1000),
        materials_total,
        labour_total,
        overhead_variable,
        overhead_fixed: req.fixed_overhead.clone(),
        overhead_total,
        cost_of_goods_sold,
        operating_profit: gross_profit.minus(&req.operating_expenses),
        gross_profit,
        operating_expenses: req.operating_expenses.clone(),
        total_assets: Money::from_i64(1_000_000),
        total_equity: Money::from_i64(600_000),
    }
}

/// `master-budget-service /prepare`.
///
/// The crate keeps the figures flat; the service published them as six named statements, so the
/// adapter regroups them. Inventory openings and closings are the fixed 1000 the service assumes.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let number = |key: &str| figure(payload, key);
    let request = MasterBudgetRequest {
        company_id: text(payload, "company_id"),
        budget_year: text(payload, "budget_year"),
        expected_sales_units: number("expected_sales_units")?,
        selling_price_per_unit: number("selling_price_per_unit")?,
        expected_production_units: number("expected_production_units")?,
        direct_material_cost_per_unit: number("direct_material_cost_per_unit")?,
        direct_labour_cost_per_unit: number("direct_labour_cost_per_unit")?,
        variable_overhead_rate: number("variable_overhead_rate")?,
        fixed_overhead: number("fixed_overhead")?,
        operating_expenses: number("operating_expenses")?,
    };
    let result = prepare_master_budget(&request);
    Ok(serde_json::json!({
        "company_id": result.company_id,
        "budget_year": result.budget_year,
        "sales_budget": {
            "units": result.sales_units,
            "revenue": result.sales_revenue.to_fixed(2),
        },
        "production_budget": {
            "units_to_produce": result.units_to_produce,
            "opening_inventory": result.opening_inventory,
            "closing_inventory": result.closing_inventory,
        },
        "direct_materials_budget": {
            "cost_per_unit": request.direct_material_cost_per_unit.to_every_place(),
            "total_cost": result.materials_total.to_fixed(2),
        },
        "direct_labour_budget": {
            "cost_per_unit": request.direct_labour_cost_per_unit.to_every_place(),
            "total_cost": result.labour_total.to_fixed(2),
        },
        "overhead_budget": {
            "variable": result.overhead_variable.to_fixed(2),
            "fixed": result.overhead_fixed.to_fixed(2),
            "total": result.overhead_total.to_fixed(2),
        },
        "budgeted_balance_sheet": {
            "total_assets": result.total_assets.to_fixed(2),
            "total_equity": result.total_equity.to_fixed(2),
        },
        "budgeted_cash_flow": {
            "operating": result.operating_profit.to_fixed(2),
            "financing": "0.00",
        },
        "expected_profit": result.operating_profit.to_fixed(2),
        "budgeted_income_statement": {
            "revenue": result.sales_revenue.to_fixed(2),
            "cost_of_goods_sold": result.cost_of_goods_sold.to_fixed(2),
            "gross_profit": result.gross_profit.to_fixed(2),
            "operating_expenses": result.operating_expenses.to_fixed(2),
            "operating_profit": result.operating_profit.to_fixed(2),
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn master_budget_full() {
        let req = MasterBudgetRequest {
            company_id: "c1".into(),
            budget_year: "2027".into(),
            expected_sales_units: m("10000"),
            selling_price_per_unit: m("50"),
            expected_production_units: m("10500"),
            direct_material_cost_per_unit: m("12"),
            direct_labour_cost_per_unit: m("8"),
            variable_overhead_rate: m("3"),
            fixed_overhead: m("50000"),
            operating_expenses: m("80000"),
        };
        let r = prepare_master_budget(&req);
        assert_eq!(r.sales_revenue, m("500000"));
        assert_eq!(r.materials_total, m("126000"));
        assert_eq!(r.labour_total, m("84000"));
        assert_eq!(r.overhead_variable, m("31500"));
        assert_eq!(r.overhead_total, m("81500"));
        assert_eq!(r.cost_of_goods_sold, m("291500"));
        assert_eq!(r.gross_profit, m("208500"));
        assert_eq!(r.operating_profit, m("128500"));
        assert_eq!(r.total_assets, m("1000000"));
        assert_eq!(r.total_equity, m("600000"));
    }
}
