//! IAS 37: which possible payments are booked, and which are only told.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{read, text};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Provision {
    #[serde(default)]
    id: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    description: String,
    /// What is in the books now.
    #[serde(default)]
    carrying_amount: Money,
    #[serde(default)]
    best_estimate: Money,
    #[serde(default)]
    possible_outcome: Money,
    /// More likely than not.
    #[serde(default)]
    probable: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
struct Contingency {
    /// `liability` or `asset`.
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    amount: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Tax {
    #[serde(default)]
    current: Money,
    #[serde(default)]
    deferred: Money,
    #[serde(default)]
    uncertain: bool,
}

/// A provision is booked at its best estimate when it is likely to be paid.
///
/// Until 2026-12-26 one was booked when nobody said whether it is likely, an amount that could not be read was zero, and
/// the answer whether there was legal advice was not used.
pub fn assess_from_json(payload: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        company_id: Option<String>,
        #[serde(default)]
        audit_id: Option<String>,
        #[serde(default)]
        legal_advice_available: Option<bool>,
        #[serde(default)]
        provisions: Vec<Provision>,
        #[serde(default)]
        contingencies: Vec<Contingency>,
        #[serde(default)]
        tax_uncertainties: Vec<Tax>,
    }
    let request: Request = read(payload)?;
    let mut items = Vec::new();
    let mut other = Vec::new();
    let (mut total, mut booked) = (Money::zero(), 0);
    let mut open = Vec::new();
    for one in &request.provisions {
        if one.best_estimate.is_negative() || one.possible_outcome.is_negative() {
            return Err(format!("provision {}: an amount is below zero", one.id));
        }
        let status = match one.probable {
            None => {
                open.push(format!("Say whether provision {} is likely", one.id));
                "not_assessed"
            }
            Some(true) if !one.best_estimate.is_zero() => "recognized",
            Some(_) => "not_recognized",
        };
        if one.category == "legal" && request.legal_advice_available == Some(false) {
            open.push(format!("Get legal advice on provision {}", one.id));
        }
        // one that is no longer likely is taken back
        let should_be = if status == "recognized" {
            booked += 1;
            total = total.plus(&one.best_estimate);
            one.best_estimate.clone()
        } else {
            other.push(json!({
                "id": one.id,
                "description": one.description,
                "possible_amount": text(&one.possible_outcome, 2),
            }));
            Money::zero()
        };
        let movement = match status {
            "not_assessed" => Value::Null,
            _ => text(&should_be.minus(&one.carrying_amount), 2),
        };
        items.push(json!({
            "provision_id": one.id,
            "category": one.category,
            "description": one.description,
            "carrying_amount": text(&one.carrying_amount, 2),
            "best_estimate": text(&one.best_estimate, 2),
            "possible_outcome": text(&one.possible_outcome, 2),
            "recognition_status": status,
            "movement": movement,
        }));
    }
    let (mut liabilities, mut assets) = (Vec::new(), Vec::new());
    for one in &request.contingencies {
        match one.kind.as_str() {
            "liability" => liabilities.push(&one.amount),
            "asset" => assets.push(&one.amount),
            other => return Err(format!("type {other:?}: use liability or asset")),
        }
    }
    let taxes = &request.tax_uncertainties;
    let current = Money::sum(taxes.iter().map(|tax| &tax.current));
    let deferred = Money::sum(taxes.iter().map(|tax| &tax.deferred));
    let mut recommendations: Vec<String> = [
        "Ensure provisions meet recognition criteria under IAS 37",
        "Review contingent liabilities for possible recognition",
        "Document estimation techniques for provisions",
    ]
    .map(String::from)
    .to_vec();
    let complete = open.is_empty();
    recommendations.extend(open);
    Ok(json!({
        "company_id": request.company_id,
        "audit_id": request.audit_id,
        "provisions_recognized": booked,
        "total_provision_amount": text(&total, 2),
        "contingent_liabilities": liabilities.len(),
        "contingent_liability_amount": text(&Money::sum(liabilities), 2),
        "contingent_assets": assets.len(),
        "contingent_asset_amount": text(&Money::sum(assets), 2),
        "unrecognised_provisions": other,
        "provision_items": items,
        "tax_provisions": {
            "current_tax": text(&current, 2),
            "deferred_tax": text(&deferred, 2),
            "uncertain_positions": taxes.iter().filter(|tax| tax.uncertain).count(),
        },
        "disclosure_completeness": if complete { "Complete" } else { "Review required" },
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(probable: Value) -> Value {
        json!({"id": "p1", "category": "warranty", "carrying_amount": "1000",
               "best_estimate": "5000.005", "possible_outcome": "7000", "probable": probable})
    }

    #[test]
    fn a_likely_payment_is_booked_and_an_unlikely_one_is_told() {
        let asked = json!({"provisions": [one(json!(true)), one(json!(false))]});
        let out = assess_from_json(&asked).unwrap();
        assert_eq!(out["provisions_recognized"], 1);
        assert_eq!(out["total_provision_amount"], "5000.00");
        assert_eq!(out["provision_items"][0]["movement"], "4000.00");
        assert_eq!(out["provision_items"][1]["movement"], "-1000.00");
        assert_eq!(
            out["unrecognised_provisions"][0]["possible_amount"],
            "7000.00"
        );
        assert_eq!(out["disclosure_completeness"], "Complete");
    }

    #[test]
    fn a_payment_nobody_judged_is_not_booked() {
        let out = assess_from_json(&json!({"provisions": [one(Value::Null)]})).unwrap();
        assert_eq!(
            out["provision_items"][0]["recognition_status"],
            "not_assessed"
        );
        assert_eq!(out["total_provision_amount"], "0.00");
        assert_eq!(out["disclosure_completeness"], "Review required");
    }

    #[test]
    fn a_claim_needs_legal_advice() {
        let mut claim = one(json!(true));
        claim["category"] = json!("legal");
        let mut asked = json!({"provisions": [claim], "legal_advice_available": false});
        let out = assess_from_json(&asked).unwrap();
        assert_eq!(
            out["recommendations"][3],
            "Get legal advice on provision p1"
        );
        assert_eq!(out["disclosure_completeness"], "Review required");
        asked["legal_advice_available"] = json!(true);
        let out = assess_from_json(&asked).unwrap();
        assert_eq!(out["disclosure_completeness"], "Complete");
    }

    #[test]
    fn contingencies_and_taxes_are_added_up() {
        let out = assess_from_json(&json!({
            "contingencies": [{"type": "liability", "amount": "3000"}, {"type": "liability", "amount": "1"},
                              {"type": "asset", "amount": "123456789012345678901.55"}],
            "tax_uncertainties": [{"current": "1200", "deferred": "800", "uncertain": true},
                                  {"current": "500"}]}))
        .unwrap();
        assert_eq!(out["contingent_liabilities"], 2);
        assert_eq!(out["contingent_liability_amount"], "3001.00");
        assert_eq!(out["contingent_asset_amount"], "123456789012345678901.55");
        assert_eq!(out["tax_provisions"]["current_tax"], "1700.00");
        assert_eq!(out["tax_provisions"]["uncertain_positions"], 1);
    }

    #[test]
    fn an_amount_that_cannot_be_read_is_refused() {
        let mut bad = one(json!(true));
        bad["best_estimate"] = json!("many");
        assert!(assess_from_json(&json!({"provisions": [bad]})).is_err());
        let mut bad = one(json!(true));
        bad["best_estimate"] = json!("-1");
        assert!(assess_from_json(&json!({"provisions": [bad]})).is_err());
        assert!(assess_from_json(&json!({"contingencies": [{"type": "other"}]})).is_err());
    }
}
