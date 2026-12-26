//! corporate-tax-service: statutory corporate tax on accounting profit.
//!
//! Distinct from `corporate.rs`, which carries tax-calculation-service's
//! progressive bracket engine. This one applies a flat statutory rate to an
//! adjusted profit, nets off credits and spreads the liability over four
//! quarterly installments.
//!
//! Two behaviours are carried over from the Python service rather than
//! corrected, because the statements filed against them expect these numbers:
//! `effective_rate` divides the *net* liability by accounting profit (so it
//! falls when credits are applied), and a zero accounting profit reports a
//! zero effective rate instead of dividing by zero.

use serde::{Deserialize, Serialize};
use vimbai_common::money::two_places;
use vimbai_common::Money;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAdjustment {
    /// The service calls this `type`; `kind` stays as the Rust-side name.
    #[serde(rename = "type", alias = "kind")]
    pub kind: String,
    pub amount: Money,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxCredit {
    pub amount: Money,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorporateTaxInput {
    pub company_id: String,
    pub fiscal_year: i64,
    pub accounting_profit: Money,
    #[serde(default)]
    pub adjustments: Vec<TaxAdjustment>,
    pub statutory_rate: Money,
    #[serde(default)]
    pub credits: Vec<TaxCredit>,
    #[serde(default)]
    pub estimated_payments: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Installment {
    pub quarter: i32,
    pub due_date: String,
    #[serde(serialize_with = "two_places")]
    pub amount: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CorporateTaxResult {
    pub company_id: String,
    pub fiscal_year: i64,
    #[serde(serialize_with = "two_places")]
    pub accounting_profit: Money,
    #[serde(serialize_with = "two_places")]
    pub taxable_income: Money,
    #[serde(serialize_with = "two_places")]
    pub tax_before_credits: Money,
    #[serde(serialize_with = "two_places")]
    pub total_credits: Money,
    #[serde(serialize_with = "two_places")]
    pub net_tax_liability: Money,
    pub effective_rate: Money,
    #[serde(serialize_with = "two_places")]
    pub estimated_payments: Money,
    #[serde(serialize_with = "two_places")]
    pub balance_due: Money,
    pub installment_schedule: Vec<Installment>,
}

/// Adjustments are signed by their `kind`: anything other than "addition" is
/// a deduction, which mirrors the Python `else` branch exactly.
pub fn statutory_corporate_tax(input: &CorporateTaxInput) -> CorporateTaxResult {
    let mut taxable = input.accounting_profit.clone();
    for adjustment in &input.adjustments {
        if adjustment.kind == "addition" {
            taxable = taxable.plus(&adjustment.amount);
        } else {
            taxable = taxable.minus(&adjustment.amount);
        }
    }
    let taxable = taxable.max_zero();

    let tax_before = taxable.times(&input.statutory_rate);
    let total_credits = Money::sum(input.credits.iter().map(|c| &c.amount));
    let net_tax = tax_before.minus(&total_credits).max_zero();
    let balance = net_tax.minus(&input.estimated_payments).max_zero();

    // the four parts add up to the tax, to the cent
    let quarters = net_tax.allocate(&[1, 1, 1, 1].map(Money::from_i64), 2);
    let installment_schedule = (1..)
        .zip(quarters)
        .map(|(quarter, amount): (i32, Money)| Installment {
            quarter,
            due_date: format!("{}-{:02}-15", input.fiscal_year, quarter * 3),
            amount,
        })
        .collect();

    CorporateTaxResult {
        company_id: input.company_id.clone(),
        fiscal_year: input.fiscal_year,
        accounting_profit: input.accounting_profit.round(2),
        taxable_income: taxable.round(2),
        tax_before_credits: tax_before.round(2),
        total_credits: total_credits.round(2),
        effective_rate: net_tax.over(&input.accounting_profit).round(4),
        net_tax_liability: net_tax.round(2),
        estimated_payments: input.estimated_payments.round(2),
        balance_due: balance.round(2),
        installment_schedule,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputeTaxInput {
    pub company_id: String,
    pub tax_year: i64,
    pub revenue: Money,
    pub deductible_expenses: Money,
    #[serde(default)]
    pub capital_allowances: Money,
    /// In percent, such as 25. It has to be sent; until 2026-12-26 it was 25 when it was not.
    pub tax_rate: Money,
    #[serde(default)]
    pub credits: Money,
}

/// `/compute`, the backward-compatible flat-rate view.
///
/// Taxable income is never negative, and the effective rate is zero when no revenue
/// is stated rather than a division by nothing.
pub fn compute_tax(input: &ComputeTaxInput) -> serde_json::Value {
    let taxable = input
        .revenue
        .minus(&input.deductible_expenses)
        .minus(&input.capital_allowances)
        .max_zero();
    let hundred = Money::from_i64(100);
    let tax_owed = taxable.times(&input.tax_rate).over(&hundred);
    let net = tax_owed.minus(&input.credits).max_zero();
    serde_json::json!({
        "taxable_income": taxable.to_fixed(2),
        "tax_owed": tax_owed.to_fixed(2),
        "net_tax_liability": net.to_fixed(2),
        "effective_rate": net.times(&hundred).over(&input.revenue).to_fixed(2),
    })
}

pub fn compute_tax_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    let input: ComputeTaxInput =
        serde_json::from_value(payload.clone()).map_err(|e| format!("invalid request: {e}"))?;
    Ok(compute_tax(&input))
}

/// `corporate_tax_json`'s body, reachable as a plain JSON adapter for the HTTP
/// interface.
pub fn statutory_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    let input: CorporateTaxInput =
        serde_json::from_value(payload.clone()).map_err(|e| format!("invalid request: {e}"))?;
    serde_json::to_value(statutory_corporate_tax(&input)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn fixture() -> CorporateTaxInput {
        CorporateTaxInput {
            company_id: "c1".into(),
            fiscal_year: 2026,
            accounting_profit: m("500000"),
            adjustments: vec![
                TaxAdjustment {
                    kind: "addition".into(),
                    amount: m("20000"),
                    description: "disallowed".into(),
                },
                TaxAdjustment {
                    kind: "deduction".into(),
                    amount: m("5000"),
                    description: "exempt".into(),
                },
            ],
            statutory_rate: m("0.25"),
            credits: vec![TaxCredit {
                amount: m("3000"),
                description: "credit".into(),
            }],
            estimated_payments: m("40000"),
        }
    }

    #[test]
    fn matches_the_service_reference_fixture() {
        let result = statutory_corporate_tax(&fixture());
        assert_eq!(result.taxable_income, m("515000"));
        assert_eq!(result.tax_before_credits, m("128750"));
        assert_eq!(result.total_credits, m("3000"));
        assert_eq!(result.net_tax_liability, m("125750"));
        assert_eq!(result.balance_due, m("85750"));
        assert_eq!(result.installment_schedule.len(), 4);
        assert_eq!(result.installment_schedule[0].amount, m("31437.5"));
        assert_eq!(result.installment_schedule[3].due_date, "2026-12-15");
    }

    #[test]
    fn effective_rate_is_net_of_credits() {
        let result = statutory_corporate_tax(&fixture());
        assert_eq!(result.effective_rate, m("0.2515"));
    }

    #[test]
    fn zero_profit_stays_flat() {
        let mut input = fixture();
        input.accounting_profit = m("0");
        input.adjustments.clear();
        input.credits.clear();
        input.estimated_payments = m("0");
        let result = statutory_corporate_tax(&input);
        assert_eq!(result.effective_rate, m("0"));
        assert_eq!(result.net_tax_liability, m("0"));
        assert_eq!(result.balance_due, m("0"));
        assert!(result
            .installment_schedule
            .iter()
            .all(|i| i.amount.is_zero() && i.due_date.starts_with("2026-")));
    }

    #[test]
    fn deduction_swallows_the_profit_floor() {
        let mut input = fixture();
        input.accounting_profit = m("10000");
        input.adjustments = vec![TaxAdjustment {
            kind: "deduction".into(),
            amount: m("25000"),
            description: "exempt".into(),
        }];
        let result = statutory_corporate_tax(&input);
        assert_eq!(result.taxable_income, m("0"));
        assert_eq!(result.tax_before_credits, m("0"));
    }

    #[test]
    fn the_four_parts_add_up_to_the_tax() {
        let mut input = fixture();
        input.accounting_profit = m("100000.10");
        let result = statutory_corporate_tax(&input);
        let parts = result.installment_schedule.iter().map(|i| &i.amount);
        assert_eq!(Money::sum(parts), result.net_tax_liability);
    }

    #[test]
    fn the_simple_view_needs_the_rate() {
        let asked = serde_json::json!({
            "company_id": "c1", "tax_year": 2026, "revenue": 100, "deductible_expenses": 1
        });
        assert!(compute_tax_from_json(&asked)
            .unwrap_err()
            .contains("tax_rate"));
    }

    #[test]
    fn the_simple_view_keeps_every_digit() {
        let out = compute_tax_from_json(&serde_json::json!({
            "company_id": "c1", "tax_year": 2026, "revenue": "123456789012345678901.00",
            "deductible_expenses": "1", "tax_rate": 10
        }))
        .unwrap();
        assert_eq!(out["tax_owed"], "12345678901234567890.00");
        assert_eq!(out["effective_rate"], "10.00");
    }
}
