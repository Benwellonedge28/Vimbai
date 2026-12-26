#![forbid(unsafe_code)]
//! Tax math: progressive/tax-type calculation, capital gains, corporate
//! tax provision (deferred tax), group consolidation, R&D credits,
//! transfer pricing and tax risk assessment.
//!
//! Ported from: tax-calculation-service, tax-service,
//! tax-provision-service, group-tax-service, r-and-d-tax-service,
//! tax-return-preparation-service and tax-risk-service.
//!
//! Pure computation only. Vimbai never moves money; these are
//! record-keeping calculations.

pub mod capital_gains;
pub mod corporate;
pub mod filings;
pub mod group;
pub mod rd_credit;
pub mod returns;
pub mod risk;
pub mod service;
pub mod statutory;
pub mod transfer_pricing;

use serde_json::Value;
use vimbai_common::money::amount_of;
use vimbai_common::Money;

/// The figure of that name, zero when it was not sent. One that cannot be read is refused by name.
fn figure(from: &Value, key: &str) -> Result<Money, String> {
    amount_of(from.get(key)).map_err(|why| format!("{key}: {why}"))
}

/// The figure `key` of every row in the list `list`.
fn figures(from: &Value, list: &str, key: &str) -> Result<Vec<Money>, String> {
    let rows = from.get(list).and_then(Value::as_array);
    rows.into_iter()
        .flatten()
        .map(|row| figure(row, key).map_err(|why| format!("{list}: {why}")))
        .collect()
}

/// So many hundredths.
fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

pub use capital_gains::{capital_gains_tax, CapitalGainsResult};
pub use corporate::{
    calculate_progressive_tax, calculate_tax, default_zw_brackets, tax_provision, TaxBracket,
    TaxCalculation, TaxProvisionRequest, TaxProvisionResult, TaxType, TempDifference,
    TempDifferenceType,
};
pub use group::{consolidate_group_tax, GroupTaxRequest, GroupTaxResult, SubsidiaryTax};
pub use rd_credit::{rd_credit_claim, Expenditure, RdClaimResult};
pub use returns::{prepare_tax_return, TaxComponent, TaxReturnRequest, TaxReturnResult};
pub use risk::{assess_tax_risk, RiskLevel, TaxRisk, TaxRiskAssessment, TaxRiskRequest};
pub use statutory::{
    statutory_corporate_tax, CorporateTaxInput, CorporateTaxResult, Installment, TaxAdjustment,
    TaxCredit,
};
pub use transfer_pricing::{transfer_pricing, TransferPricingResult};

/// `statutory-filing-service /assess`.
pub fn statutory_filing_assess_from_json(
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    filings::assess(payload)
}

/// `tax-return-preparation-service /prepare`.
///
/// The service carried the fiscal year as text and added three fields the calculator does not
/// produce - the credits applied, a filing status and three standing recommendations. Those are
/// shaped here so the answer matches what clients already receive.
pub fn tax_return_preparation_from_json(
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let rows = |list: &str| -> Result<Vec<std::collections::BTreeMap<String, Money>>, String> {
        let rows = payload.get(list).and_then(Value::as_array);
        let rows = rows.into_iter().flatten().map(|row| {
            let mut read = std::collections::BTreeMap::new();
            // the other fields are words, such as a description
            for key in [
                "adjustment",
                "dtl_assets",
                "dtl_liabilities",
                "credit_amount",
            ] {
                if row.get(key).is_some() {
                    let amount = figure(row, key).map_err(|why| format!("{list}: {why}"))?;
                    read.insert(key.to_string(), amount);
                }
            }
            Ok(read)
        });
        rows.collect()
    };
    let fiscal_year = match payload.get("fiscal_year") {
        Some(serde_json::Value::String(text)) => text.parse::<i64>().unwrap_or(0),
        Some(serde_json::Value::Number(number)) => number.as_i64().unwrap_or(0),
        _ => 0,
    };
    let credits = Money::sum(&figures(payload, "tax_credits", "credit_amount")?);

    let request = returns::TaxReturnRequest {
        company_id: payload
            .get("company_id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        fiscal_year,
        accounting_profit: figure(payload, "accounting_profit")?,
        tax_rate: service::sent_rate(payload, "tax_rate")?
            .ok_or("tax_rate: send it as a part of one, such as 0.25")?,
        permanent_differences: rows("permanent_differences")?,
        temporary_differences: rows("temporary_differences")?,
        tax_credits: rows("tax_credits")?,
    };
    let result = returns::prepare_tax_return(&request);
    let mut value = serde_json::to_value(&result).map_err(|err| err.to_string())?;
    let object = value.as_object_mut().ok_or("expected an object")?;
    object.insert(
        "fiscal_year".into(),
        payload
            .get("fiscal_year")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    );
    object.insert(
        "tax_credits_applied".into(),
        serde_json::json!(credits.to_fixed(2)),
    );
    object.insert(
        "return_status".into(),
        serde_json::json!("ready_for_filing"),
    );
    object.insert(
        "recommendations".into(),
        serde_json::json!([
            "Review all tax positions",
            "Ensure documentation is complete",
            "File before deadline",
        ]),
    );
    Ok(value)
}

/// `tax-service /calculate`.
pub fn tax_calculate_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    service::calculate(payload)
}

/// `tax-service /provision`.
pub fn tax_provision_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    service::provision(payload)
}

/// `tax-service /transfer-pricing`.
pub fn tax_transfer_pricing_from_json(
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    transfer_pricing::assess(payload)
}

/// `tax-service /compliance`.
pub fn tax_compliance_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    service::compliance(payload)
}
