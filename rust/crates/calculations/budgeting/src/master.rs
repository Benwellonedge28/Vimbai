#![forbid(unsafe_code)]
//! Master budget, ported from master-budget-service `/prepare`.
//! The stock, the balance sheet and the financing are the figures the
//! caller sends; one that was not sent is null and named in `not_sent`.
//! Until 2026-12-26 they were the same fixed figures for every company.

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
    #[serde(default)]
    pub opening_inventory: Option<Money>,
    #[serde(default)]
    pub closing_inventory: Option<Money>,
    #[serde(default)]
    pub total_assets: Option<Money>,
    #[serde(default)]
    pub total_equity: Option<Money>,
    #[serde(default)]
    pub financing: Option<Money>,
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
        materials_total,
        labour_total,
        overhead_variable,
        overhead_fixed: req.fixed_overhead.clone(),
        overhead_total,
        cost_of_goods_sold,
        operating_profit: gross_profit.minus(&req.operating_expenses),
        gross_profit,
        operating_expenses: req.operating_expenses.clone(),
    }
}

/// `master-budget-service /prepare`.
///
/// The crate keeps the figures flat; the service published them as six named statements, so the
/// adapter regroups them.
pub fn prepare_from_json(payload: &Value) -> Result<Value, String> {
    let number = |key: &str| figure(payload, key);
    let mut not_sent = Vec::new();
    let mut if_sent = |key: &'static str| {
        if payload.get(key).is_none_or(Value::is_null) {
            not_sent.push(key);
            return Ok(None);
        }
        number(key).map(Some)
    };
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
        opening_inventory: if_sent("opening_inventory")?,
        closing_inventory: if_sent("closing_inventory")?,
        total_assets: if_sent("total_assets")?,
        total_equity: if_sent("total_equity")?,
        financing: if_sent("financing")?,
    };
    let result = prepare_master_budget(&request);
    let shown = |amount: &Option<Money>| amount.as_ref().map(|amount| amount.to_fixed(2));
    Ok(serde_json::json!({
        "not_sent": not_sent,
        "company_id": result.company_id,
        "budget_year": result.budget_year,
        "sales_budget": {
            "units": result.sales_units,
            "revenue": result.sales_revenue.to_fixed(2),
        },
        "production_budget": {
            "units_to_produce": result.units_to_produce,
            "opening_inventory": request.opening_inventory,
            "closing_inventory": request.closing_inventory,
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
            "total_assets": shown(&request.total_assets),
            "total_equity": shown(&request.total_equity),
        },
        "budgeted_cash_flow": {
            "operating": result.operating_profit.to_fixed(2),
            "financing": shown(&request.financing),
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
            opening_inventory: None,
            closing_inventory: None,
            total_assets: None,
            total_equity: None,
            financing: None,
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
    }

    #[test]
    fn figures_nobody_sent_are_named_and_not_made_up() {
        let out = prepare_from_json(&serde_json::json!({
            "company_id": "c-1", "total_assets": "750000", "opening_inventory": 40,
            "expected_sales_units": 1, "selling_price_per_unit": 1, "expected_production_units": 1,
            "direct_material_cost_per_unit": 0, "direct_labour_cost_per_unit": 0,
            "variable_overhead_rate": 0, "fixed_overhead": 0, "operating_expenses": 0
        }))
        .unwrap();
        assert_eq!(out["budgeted_balance_sheet"]["total_assets"], "750000.00");
        assert_eq!(out["production_budget"]["opening_inventory"], "40");
        assert!(out["budgeted_balance_sheet"]["total_equity"].is_null());
        assert_eq!(
            out["not_sent"],
            serde_json::json!(["closing_inventory", "total_equity", "financing"])
        );
        // without sales there is no budget at all
        let nothing = prepare_from_json(&serde_json::json!({"company_id": "c-1"}));
        assert!(nothing.unwrap_err().starts_with("expected_sales_units"));
    }
}
