//! Corporation tax: computation, interim provision, transfer pricing and a filing receipt.
//!
//! The rate is the one the caller sends as `tax_rate`, or else the one from a table of four places. For any other place it
//! has to be sent: until 2026-12-26 such a place was charged 25% without a word.
//!
//! `gross_income` is taxable income plus deductions, not gross income, and the field named `taxable_income` in the answer is
//! the amount left after deductions. Both names are kept because clients read them.
//!
//! The tax set aside for a period is its own income times the rate for the year. Deferred tax comes from temporary
//! differences only, because a permanent one never turns round: a `taxable` one is a liability and a `deductible` one an
//! asset. Until 2026-12-26 a year was counted more than once, and the two balances were swapped.
//!
//! Transaction and filing identifiers are the caller's; a pure function has neither.

use serde_json::{Map, Value};
use vimbai_common::Money;

use crate::{figure, figures, hundredths};

fn known_rate(jurisdiction: &str) -> Option<Money> {
    let rate = match jurisdiction {
        "US_FEDERAL" => 21,
        "US_STATE" => 5,
        "UK" => 25,
        "EU" => 23,
        _ => return None,
    };
    Some(hundredths(rate))
}

/// The rate that was sent under this name, as a part of one, or nothing.
fn sent_rate(payload: &Value, key: &str) -> Result<Option<Money>, String> {
    if payload.get(key).is_none_or(Value::is_null) {
        return Ok(None);
    }
    let rate = figure(payload, key)?;
    if rate.is_negative() || rate > Money::from_i64(1) {
        return Err(format!("{key}: send it as a part of one, such as 0.25"));
    }
    Ok(Some(rate))
}

/// `POST /calculate`.
pub fn calculate(payload: &Value) -> Result<Value, String> {
    let jurisdiction = payload.get("jurisdiction").and_then(Value::as_str);
    let jurisdiction = jurisdiction.unwrap_or_default();
    let rate = sent_rate(payload, "tax_rate")?
        .or_else(|| known_rate(jurisdiction))
        .ok_or_else(|| {
            format!("tax_rate: send it, because the rate of `{jurisdiction}` is not known")
        })?;
    let declared_income = figure(payload, "taxable_income")?;
    let deductions = Money::sum(&figures(payload, "deductions", "amount")?);
    let credits = Money::sum(&figures(payload, "tax_credits", "amount")?);
    let taxable = declared_income.minus(&deductions).max_zero();
    let gross_tax = taxable.times(&rate);
    let net_tax = gross_tax.minus(&credits).max_zero();
    let effective_rate = net_tax.times(&Money::from_i64(100)).over(&declared_income);

    let mut out = Map::new();
    for key in ["company_id", "jurisdiction", "tax_type"] {
        out.insert(key.into(), payload.get(key).cloned().unwrap_or(Value::Null));
    }
    out.insert("tax_rate".into(), rate.to_every_place().into());
    for (name, amount) in [
        ("gross_income", declared_income.plus(&deductions)),
        ("total_deductions", deductions),
        ("taxable_income", taxable),
        ("gross_tax", gross_tax),
        ("tax_credits", credits),
        ("net_tax", net_tax),
        ("effective_rate", effective_rate),
    ] {
        out.insert(name.into(), amount.to_fixed(2).into());
    }
    Ok(Value::Object(out))
}

/// `POST /provision`. `interim_periods` is the number of periods in the year. A period whose income was not sent has not
/// happened yet and is left out.
pub fn provision(payload: &Value) -> Result<Value, String> {
    let periods = payload.get("interim_periods").and_then(Value::as_u64);
    let periods = periods.unwrap_or(0);
    let rate = sent_rate(payload, "expected_annual_rate")?
        .ok_or("expected_annual_rate: send the tax rate expected for the year")?;
    let incomes = payload.get("period_income").and_then(Value::as_array);
    let incomes = incomes.map(Vec::as_slice).unwrap_or_default();
    if incomes.len() as u64 > periods {
        return Err(format!(
            "period_income: {} were sent for a year of {periods} periods",
            incomes.len()
        ));
    }

    let mut rows = Vec::with_capacity(incomes.len());
    let mut to_date = Money::zero();
    for (number, income) in (1..).zip(incomes) {
        let income = vimbai_common::money::amount_of(Some(income))
            .map_err(|why| format!("period_income {number}: {why}"))?;
        to_date = to_date.plus(&income);
        // what the year comes to when the rest of it goes on like this
        let annualized = to_date
            .times(&Money::from_u64(periods))
            .over(&Money::from_i64(number));
        rows.push(serde_json::json!({
            "period": number,
            "provision": income.times(&rate).to_fixed(2),
            "income": income.to_fixed(2),
            "annualized_income": annualized.to_fixed(2),
        }));
    }

    let deferred = deferred_tax(payload, &rate)?;
    let shown = |of: fn(&(Money, Money)) -> &Money| deferred.as_ref().map(|d| of(d).to_fixed(2));
    Ok(serde_json::json!({
        "company_id": payload.get("company_id"),
        "provision_periods": rows,
        "total_provision": to_date.times(&rate).to_fixed(2),
        "deferred_tax_assets": shown(|d| &d.0),
        "deferred_tax_liabilities": shown(|d| &d.1),
        "effective_tax_rate": rate.times(&Money::from_i64(100)).to_fixed(2),
        "reconciliation": if deferred.is_some() {
            serde_json::json!([])
        } else {
            serde_json::json!(["Deferred tax: say for each temporary difference whether its type is `taxable` or `deductible`"])
        },
    }))
}

/// The deferred tax assets and liabilities, or nothing when a temporary difference does not say which of the two it is.
fn deferred_tax(payload: &Value, rate: &Money) -> Result<Option<(Money, Money)>, String> {
    let amounts = figures(payload, "temporary_differences", "amount")?;
    let rows = payload
        .get("temporary_differences")
        .and_then(Value::as_array);
    let mut assets = Money::zero();
    let mut liabilities = Money::zero();
    for (row, amount) in rows.into_iter().flatten().zip(amounts) {
        let tax = amount.times(rate);
        match row.get("type").and_then(Value::as_str) {
            Some("deductible") => assets = assets.plus(&tax),
            Some("taxable") => liabilities = liabilities.plus(&tax),
            _ => return Ok(None),
        }
    }
    Ok(Some((assets, liabilities)))
}

/// `POST /transfer-pricing`.
pub fn transfer_pricing(payload: &Value) -> Result<Value, String> {
    let transaction = figure(payload, "transaction_amount")?;
    let comparables = payload.get("comparable_data").and_then(Value::as_array);
    let comparables = comparables.map(Vec::as_slice).unwrap_or_default();
    let mut prices = Vec::with_capacity(comparables.len());
    for row in comparables {
        prices.push(if row.get("price").is_none_or(Value::is_null) {
            transaction.clone()
        } else {
            figure(row, "price")?
        });
    }
    let average = Money::sum(&prices).over(&Money::from_u64(prices.len() as u64));
    let adjustment = transaction.minus(&average);

    let mut out = Map::new();
    for key in ["company_id", "transaction_id"] {
        if let Some(value) = payload.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    let compliant = adjustment.abs() < average.times(&hundredths(5));
    for (name, value) in [
        ("arm_length_amount", average.to_fixed(2)),
        ("adjustment_required", adjustment.to_fixed(2)),
        ("method_used", "Comparable Uncontrolled Price".into()),
        ("range_low", average.times(&hundredths(90)).to_fixed(2)),
        ("range_high", average.times(&hundredths(110)).to_fixed(2)),
        (
            "compliance_status",
            if compliant {
                "compliant"
            } else {
                "review_required"
            }
            .into(),
        ),
    ] {
        out.insert(name.into(), value.into());
    }
    Ok(Value::Object(out))
}

/// `POST /compliance`.
///
/// This repeats what the caller says; nothing is sent to a tax office from here. A return is `filed` only when the caller
/// gives the date it was filed on. The penalty and the next date are the caller's, or null. Until 2026-12-26 it always said
/// `filed`, without a penalty, and with 2024-04-15 as the next date.
pub fn compliance(payload: &Value) -> Result<Value, String> {
    let mut out = Map::new();
    let sent = |key: &str| payload.get(key).cloned().unwrap_or(Value::Null);
    for key in ["filing_id", "filed_date"] {
        if let Some(value) = payload.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    let filed = sent("filed_date")
        .as_str()
        .is_some_and(|date| !date.trim().is_empty());
    out.insert("company_id".into(), sent("company_id"));
    out.insert(
        "status".into(),
        if filed { "filed" } else { "not_filed" }.into(),
    );
    let amounts = payload.get("amounts").cloned();
    out.insert(
        "amounts_confirmed".into(),
        amounts.unwrap_or(serde_json::json!({})),
    );
    out.insert("penalties_interest".into(), sent("penalties_interest"));
    out.insert("next_filing_date".into(), sent("next_filing_date"));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn calc() -> Value {
        json!({
            "company_id": "c-1", "jurisdiction": "UK", "tax_type": "corporation",
            "taxable_income": 1_000_000.0,
            "deductions": [{"amount": 50_000.0}, {"amount": 25_000.0}],
            "tax_credits": [{"amount": 10_000.0}],
            "period_start": "2026-01-01", "period_end": "2026-12-31"
        })
    }

    #[test]
    fn gross_income_is_declared_income_plus_deductions() {
        let out = calculate(&calc()).unwrap();
        assert_eq!(out["gross_income"], json!("1075000.00"));
        assert_eq!(out["total_deductions"], json!("75000.00"));
        assert_eq!(out["taxable_income"], json!("925000.00"));
        assert_eq!(out["gross_tax"], json!("231250.00"));
        assert_eq!(out["net_tax"], json!("221250.00"));
    }

    #[test]
    fn the_effective_rate_divides_by_the_declared_income() {
        let out = calculate(&calc()).unwrap();
        // 221_250 / 1_000_000, not over the reduced taxable figure
        assert_eq!(out["effective_rate"], json!("22.12"));
    }

    #[test]
    fn an_unlisted_jurisdiction_needs_its_rate() {
        let mut payload = calc();
        payload["jurisdiction"] = json!("ZW");
        assert!(calculate(&payload).unwrap_err().contains("tax_rate"));
        payload["tax_rate"] = json!("0.2575");
        let out = calculate(&payload).unwrap();
        assert_eq!(out["tax_rate"], json!("0.2575"));
        assert_eq!(out["gross_tax"], json!("238187.50"));
        payload["tax_rate"] = json!(25.75);
        assert!(calculate(&payload).unwrap_err().contains("0.25"));
    }

    #[test]
    fn deductions_cannot_make_taxable_income_negative() {
        let out = calculate(&json!({
            "company_id": "c-1", "jurisdiction": "US_FEDERAL", "tax_type": "corporation",
            "taxable_income": 100.0, "deductions": [{"amount": 500.0}]
        }))
        .unwrap();
        assert_eq!(out["taxable_income"], json!("0.00"));
        assert_eq!(out["gross_tax"], json!("0.00"));
    }

    #[test]
    fn each_period_carries_the_tax_on_its_own_income() {
        let mut asked = json!({
            "company_id": "c-1", "interim_periods": 4, "expected_annual_rate": 0.25,
            "period_income": [100_000.0, 120_000.0]
        });
        let out = provision(&asked).unwrap();
        let periods = &out["provision_periods"];
        assert_eq!(periods[0]["provision"], json!("25000.00"));
        assert_eq!(periods[0]["annualized_income"], json!("400000.00"));
        assert_eq!(periods[1]["provision"], json!("30000.00"));
        // 220,000 in half a year
        assert_eq!(periods[1]["annualized_income"], json!("440000.00"));
        assert!(periods[2].is_null());
        assert_eq!(out["total_provision"], json!("55000.00"));

        asked["interim_periods"] = json!(1);
        assert!(provision(&asked).unwrap_err().contains("period_income"));
        asked["expected_annual_rate"] = Value::Null;
        assert!(provision(&asked)
            .unwrap_err()
            .contains("expected_annual_rate"));
    }

    #[test]
    fn deferred_tax_comes_from_temporary_differences_of_a_known_type() {
        let mut asked = json!({
            "interim_periods": 1, "expected_annual_rate": 0.25,
            "permanent_differences": [{"amount": 40_000.0}],
            "temporary_differences": [
                {"amount": 80_000.0, "type": "taxable"},
                {"amount": 20_000.0, "type": "deductible"}
            ]
        });
        let out = provision(&asked).unwrap();
        assert_eq!(out["deferred_tax_liabilities"], json!("20000.00"));
        assert_eq!(out["deferred_tax_assets"], json!("5000.00"));
        assert_eq!(out["reconciliation"], json!([]));

        asked["temporary_differences"][1] = json!({"amount": 20_000.0});
        let out = provision(&asked).unwrap();
        assert_eq!(out["deferred_tax_liabilities"], Value::Null);
        assert_eq!(out["deferred_tax_assets"], Value::Null);
        assert!(out["reconciliation"][0].as_str().unwrap().contains("type"));
    }

    #[test]
    fn transfer_pricing_flags_a_move_beyond_five_percent() {
        let out = transfer_pricing(&json!({
            "company_id": "c-1", "related_party_id": "rp-1", "transaction_type": "services",
            "transaction_amount": 1_200_000.0, "currency": "USD",
            "comparable_data": [{"price": 1_000_000.0}, {"price": 1_050_000.0}]
        }))
        .unwrap();
        // average 1_025_000, adjustment 175_000, well beyond five percent
        assert_eq!(out["arm_length_amount"], json!("1025000.00"));
        assert_eq!(out["adjustment_required"], json!("175000.00"));
        assert_eq!(out["compliance_status"], json!("review_required"));
    }

    #[test]
    fn no_comparables_benchmarks_against_zero_rather_than_the_transaction() {
        // The fallback price only applies per comparable row, so an empty list averages to zero and
        // the whole transaction looks like an adjustment.
        let out = transfer_pricing(&json!({
            "company_id": "c-1", "transaction_amount": 500_000.0, "comparable_data": []
        }))
        .unwrap();
        assert_eq!(out["arm_length_amount"], json!("0.00"));
        assert_eq!(out["adjustment_required"], json!("500000.00"));
        assert_eq!(out["compliance_status"], json!("review_required"));
    }

    #[test]
    fn a_return_is_filed_only_when_the_caller_gives_the_date() {
        let mut asked = json!({"company_id": "c-1", "amounts": {"tax": "221250.00"}});
        let out = compliance(&asked).unwrap();
        assert_eq!(out["status"], json!("not_filed"));
        assert_eq!(out["next_filing_date"], Value::Null);
        assert_eq!(out["penalties_interest"], Value::Null);
        assert_eq!(out["amounts_confirmed"]["tax"], json!("221250.00"));

        asked["filed_date"] = json!("2026-12-20");
        asked["next_filing_date"] = json!("2027-12-31");
        let out = compliance(&asked).unwrap();
        assert_eq!(out["status"], json!("filed"));
        assert_eq!(out["next_filing_date"], json!("2027-12-31"));
    }
}
