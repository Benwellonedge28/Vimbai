#![forbid(unsafe_code)]
//! The breakdowns beside a consolidated statement: eliminations, the outside owners' share, goodwill on acquisition,
//! currency translation and validation. The statement itself is in `consolidation.rs`.
//!
//! Nothing is filled in for the caller. A figure that was not sent leaves the answers that need it `null`, or out, and is
//! named in `missing_figures`. A check that was not made says so; it does not say that it passed.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::Money;

use crate::consolidation::{check_percentage, share_of, shown, shown_or_null, MissingFigure};

#[derive(Debug, Clone, Deserialize)]
struct Subsidiary {
    subsidiary_id: String,
    #[serde(default)]
    subsidiary_name: String,
    #[serde(default)]
    ownership_percentage: Option<Money>,
    #[serde(default)]
    non_controlling_interests_percentage: Option<Money>,
    #[serde(default)]
    financial_data: BTreeMap<String, Option<Money>>,
}

impl Subsidiary {
    /// The part of the company that others own: as stated, or else what the group does not own.
    fn outside_percentage(&self) -> Result<Money, String> {
        let hundred = Money::from_i64(100);
        let percentage = match (
            &self.non_controlling_interests_percentage,
            &self.ownership_percentage,
        ) {
            (Some(stated), _) => stated.clone(),
            (None, Some(owned)) => hundred.minus(owned),
            (None, None) => {
                return Err(format!(
                    "{} needs an ownership_percentage",
                    self.subsidiary_id
                ))
            }
        };
        check_percentage("non_controlling_interests_percentage", &percentage)?;
        Ok(percentage)
    }

    /// A figure of this company, noted as missing when it was not sent.
    fn figure(&self, name: &str, missing: &mut Vec<MissingFigure>) -> Option<Money> {
        let found = self.financial_data.get(name).cloned().flatten();
        if found.is_none() {
            missing.push(MissingFigure {
                company: self.subsidiary_id.clone(),
                figure: name.to_string(),
            });
        }
        found
    }
}

fn usd() -> String {
    "USD".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct Txn {
    transaction_id: String,
    transaction_type: String,
    #[serde(default)]
    parent_party: String,
    #[serde(default)]
    subsidiary_party: String,
    amount: Money,
    #[serde(default = "usd")]
    currency: String,
    #[serde(default)]
    transaction_date: String,
}

#[derive(Debug, Deserialize)]
struct ConsolidationBody {
    parent_company_id: String,
    #[serde(default)]
    period: String,
    #[serde(default)]
    subsidiaries: Vec<Subsidiary>,
    #[serde(default)]
    intercompany_transactions: Vec<Txn>,
}

fn read<T: serde::de::DeserializeOwned>(payload: &Value) -> Result<T, String> {
    serde_json::from_value(payload.clone()).map_err(|e| format!("invalid request: {e}"))
}

/// `/eliminations`: every transaction is eliminated and categorised by type.
/// A transaction whose type is not one of the known kinds is reported back whole.
pub fn eliminations(payload: &Value) -> Result<Value, String> {
    let body: ConsolidationBody = read(payload)?;
    let transactions = &body.intercompany_transactions;
    let of = |kind: &str| {
        let amounts = transactions
            .iter()
            .filter(|one| one.transaction_type == kind)
            .map(|one| &one.amount);
        shown(&Money::sum(amounts))
    };
    let known = [
        "receivable",
        "payable",
        "sale",
        "purchase",
        "dividend",
        "loan",
        "management_fee",
    ];
    let unmatched: Vec<Value> = transactions
        .iter()
        .filter(|one| !known.contains(&one.transaction_type.as_str()))
        .map(|one| {
            json!({
                "transaction_id": one.transaction_id,
                "transaction_type": one.transaction_type,
                "parent_party": one.parent_party,
                "subsidiary_party": one.subsidiary_party,
                "amount": one.amount,
                "currency": one.currency,
                "transaction_date": one.transaction_date,
            })
        })
        .collect();

    Ok(json!({
        "parent_company_id": body.parent_company_id,
        "period": body.period,
        "total_eliminations": shown(&Money::sum(transactions.iter().map(|one| &one.amount))),
        "asset_eliminations": of("receivable"),
        "liability_eliminations": of("payable"),
        "revenue_eliminations": of("sale"),
        "expense_eliminations": of("purchase"),
        "intercompany_dividends": of("dividend"),
        "intercompany_loans": of("loan"),
        "intercompany_management_fees": of("management_fee"),
        "unmatched_transactions": unmatched,
    }))
}

/// `/nci-calculation`: the outside owners' share of each subsidiary's profit and equity. When `nci_fair_value` is sent, the
/// adjustment is what it differs from their share of the equity.
pub fn nci(payload: &Value) -> Result<Value, String> {
    let body: ConsolidationBody = read(payload)?;
    let mut missing = Vec::new();
    let mut details = Map::new();
    let mut total_profit = Some(Money::zero());
    let mut total_equity = Some(Money::zero());

    for sub in &body.subsidiaries {
        let percent = &sub.outside_percentage()?;
        let mut share = |name: &str| {
            let amount = sub.figure(name, &mut missing)?;
            Some(share_of(&amount, percent).round(2))
        };
        let profit = share("profit");
        let equity = share("equity");
        // the totals are of the rounded shares, so that the page adds up
        let add = |total: Option<Money>, part: &Option<Money>| Some(total?.plus(part.as_ref()?));
        total_profit = add(total_profit, &profit);
        total_equity = add(total_equity, &equity);
        let mut detail = json!({
            "subsidiary_name": sub.subsidiary_name,
            "nci_percentage": percent,
            "nci_profit_share": shown_or_null(profit.as_ref()),
            "nci_equity_share": shown_or_null(equity.as_ref()),
        });
        let value = sub.financial_data.get("nci_fair_value").cloned().flatten();
        if let (Some(value), Some(equity)) = (value, &equity) {
            detail["nci_fair_value_adjustment"] = shown(&value.minus(equity));
        }
        details.insert(sub.subsidiary_id.clone(), detail);
    }

    Ok(json!({
        "parent_company_id": body.parent_company_id,
        "period": body.period,
        "subsidiary_nci_details": details,
        "total_nci_profit": shown_or_null(total_profit.as_ref()),
        "total_nci_equity": shown_or_null(total_equity.as_ref()),
        "missing_figures": missing,
    }))
}

/// `/goodwill-calculation`: what was paid, and the outside owners' part at fair value, less the net identifiable assets.
/// These are `consideration_transferred`, `fair_value_nci` and `net_identifiable_assets` in `financial_data`. A negative
/// result is a bargain purchase and is reported rather than recognised.
pub fn goodwill_on_acquisition(payload: &Value) -> Result<Value, String> {
    let body: ConsolidationBody = read(payload)?;
    let mut missing = Vec::new();
    let mut acquisitions = Vec::new();
    let mut known = Money::zero();
    let mut complete = true;

    for sub in &body.subsidiaries {
        let paid = sub.figure("consideration_transferred", &mut missing);
        let assets = sub.figure("net_identifiable_assets", &mut missing);
        // a company owned whole has no outside owners to value
        let whole = sub.ownership_percentage == Some(Money::from_i64(100));
        let outside = if whole && !sub.financial_data.contains_key("fair_value_nci") {
            Some(Money::zero())
        } else {
            sub.figure("fair_value_nci", &mut missing)
        };
        let goodwill = match (&paid, &outside, &assets) {
            (Some(paid), Some(outside), Some(assets)) => Some(paid.plus(outside).minus(assets)),
            _ => None,
        };
        let recognised = goodwill.as_ref().map(Money::max_zero);
        match &recognised {
            Some(amount) => known = known.plus(amount),
            None => complete = false,
        }
        acquisitions.push(json!({
            "subsidiary_id": sub.subsidiary_id,
            "subsidiary_name": sub.subsidiary_name,
            "consideration_transferred": shown_or_null(paid.as_ref()),
            "fair_value_nci": shown_or_null(outside.as_ref()),
            "net_identifiable_assets": shown_or_null(assets.as_ref()),
            "goodwill": shown_or_null(recognised.as_ref()),
            "bargain_purchase": goodwill.as_ref().map(Money::is_negative),
        }));
    }

    // goodwill already found has to be tested, whatever the others turn out to be
    let test = if known.is_zero() && !complete {
        Value::Null
    } else {
        json!(!known.is_zero())
    };
    Ok(json!({
        "parent_company_id": body.parent_company_id,
        "acquisitions": acquisitions,
        "total_goodwill": shown_or_null(complete.then_some(&known)),
        "impairment_test_required": test,
        "missing_figures": missing,
    }))
}

#[derive(Debug, Deserialize)]
struct TranslationBody {
    parent_id: String,
    local_currency: String,
    reporting_currency: String,
    #[serde(default)]
    exchange_rates: BTreeMap<String, Money>,
    /// The rates at the start of the period, which the adjustment is measured from.
    #[serde(default)]
    previous_exchange_rates: BTreeMap<String, Money>,
    /// The adjustment built up in earlier periods.
    #[serde(default)]
    opening_translation_adjustment: Option<Money>,
    #[serde(default)]
    balances: BTreeMap<String, Money>,
}

impl TranslationBody {
    /// The rate for the local currency. One currency is always worth one of itself.
    fn rate(&self, rates: &BTreeMap<String, Money>) -> Result<Option<Money>, String> {
        match rates.get(&self.local_currency) {
            Some(rate) if rate.is_zero() || rate.is_negative() => Err(format!(
                "the exchange rate of {} must be above zero",
                self.local_currency
            )),
            Some(rate) => Ok(Some(rate.clone())),
            None if self.local_currency == self.reporting_currency => Ok(Some(Money::from_i64(1))),
            None => Ok(None),
        }
    }
}

/// `/currency-translation`: one rate for the local currency is applied to every balance. The adjustment is what the change
/// of the rate since the start of the period did to the equity; without `previous_exchange_rates` it is not known.
pub fn currency_translation(payload: &Value) -> Result<Value, String> {
    let body: TranslationBody = read(payload)?;
    let rate = body
        .rate(&body.exchange_rates)?
        .ok_or_else(|| format!("exchange_rates has no rate for {}", body.local_currency))?;
    let previous = body.rate(&body.previous_exchange_rates)?;

    let translated: Map<String, Value> = body
        .balances
        .iter()
        .map(|(account, balance)| (account.clone(), shown(&balance.times(&rate))))
        .collect();
    let equity = body
        .balances
        .iter()
        .filter(|(account, _)| account.to_lowercase().contains("equity"))
        .map(|(_, balance)| balance);
    let equity = Money::sum(equity);
    let adjustment = previous.map(|previous| equity.times(&rate.minus(&previous)));
    let cumulative = adjustment
        .as_ref()
        .zip(body.opening_translation_adjustment.as_ref())
        .map(|(now, before)| before.plus(now));

    let mut missing = Vec::new();
    for (known, figure) in [
        (adjustment.is_some(), "previous_exchange_rates"),
        (
            body.opening_translation_adjustment.is_some(),
            "opening_translation_adjustment",
        ),
    ] {
        if !known {
            missing.push(MissingFigure {
                company: body.parent_id.clone(),
                figure: figure.to_string(),
            });
        }
    }
    Ok(json!({
        "parent_id": body.parent_id,
        "local_currency": body.local_currency,
        "reporting_currency": body.reporting_currency,
        "translated_balances": translated,
        "translation_adjustment": shown_or_null(adjustment.as_ref()),
        "cumulative_translation_adjustment": shown_or_null(cumulative.as_ref()),
        "missing_figures": missing,
    }))
}

#[derive(Debug, Deserialize)]
struct ValidationBody {
    parent_id: String,
    #[serde(default)]
    period: String,
    #[serde(default)]
    validation_rules: Vec<String>,
    #[serde(default)]
    total_assets: Option<Money>,
    #[serde(default)]
    total_liabilities: Option<Money>,
    #[serde(default)]
    total_equity: Option<Money>,
    /// What is left of the balances between the companies after elimination.
    #[serde(default)]
    intercompany_remaining: Option<Money>,
}

/// `/validate`: two checks are made here, when their figures are sent. The caller's own rules are names only, so they are
/// answered as `not_checked`. The group is valid only when every rule was checked and passed.
pub fn validate(payload: &Value) -> Result<Value, String> {
    let body: ValidationBody = read(payload)?;
    let balanced = match (
        &body.total_assets,
        &body.total_liabilities,
        &body.total_equity,
    ) {
        (Some(assets), Some(liabilities), Some(equity)) => {
            Some(assets.minus(liabilities).minus(equity))
        }
        _ => None,
    };
    let standing = [
        (
            "balance_sheet_balanced",
            balanced,
            "Assets = Liabilities + Equity",
            "total_assets, total_liabilities and total_equity are needed",
        ),
        (
            "intercompany_eliminated",
            body.intercompany_remaining.clone(),
            "All intercompany transactions eliminated",
            "intercompany_remaining is needed",
        ),
    ];

    let mut results = Vec::new();
    let mut warnings = Vec::new();
    let mut errors = Vec::new();
    for rule in &body.validation_rules {
        if standing.iter().any(|(name, ..)| name == rule) {
            continue;
        }
        results.push(json!({ "rule": rule, "status": "not_checked" }));
        warnings.push(format!("{rule} was not checked"));
    }
    for (rule, difference, passed, needed) in standing {
        let (status, details) = match difference {
            None => {
                warnings.push(format!("{rule} was not checked: {needed}"));
                ("not_checked", needed.to_string())
            }
            Some(difference) if difference.is_zero() => ("passed", passed.to_string()),
            Some(difference) => {
                let details = format!("differs by {}", difference.to_fixed(2));
                errors.push(format!("{rule}: {details}"));
                ("failed", details)
            }
        };
        results.push(json!({ "rule": rule, "status": status, "details": details }));
    }

    Ok(json!({
        "parent_id": body.parent_id,
        "period": body.period,
        "is_valid": warnings.is_empty() && errors.is_empty(),
        "validation_results": results,
        "warnings": warnings,
        "errors": errors,
    }))
}

// --- JSON boundaries used by the extension and the HTTP interface ------------

pub fn eliminations_from_json(payload: &Value) -> Result<Value, String> {
    eliminations(payload)
}

pub fn nci_from_json(payload: &Value) -> Result<Value, String> {
    nci(payload)
}

pub fn goodwill_calculation_from_json(payload: &Value) -> Result<Value, String> {
    goodwill_on_acquisition(payload)
}

pub fn currency_translation_from_json(payload: &Value) -> Result<Value, String> {
    currency_translation(payload)
}

pub fn validate_from_json(payload: &Value) -> Result<Value, String> {
    validate(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(financial_data: Value, own: i64, nci: i64) -> Value {
        json!({
            "parent_company_id": "p1",
            "period": "2026",
            "subsidiaries": [{
                "subsidiary_id": "s1",
                "subsidiary_name": "Sub s1",
                "ownership_percentage": own,
                "non_controlling_interests_percentage": nci,
                "financial_data": financial_data,
            }],
        })
    }

    #[test]
    fn eliminations_categorise_by_type_and_report_the_rest() {
        let payload = json!({
            "parent_company_id": "p1",
            "period": "2026",
            "intercompany_transactions": [
                {"transaction_id": "t1", "transaction_type": "sale", "amount": 1000.5},
                {"transaction_id": "t2", "transaction_type": "dividend", "amount": "250.25"},
                {"transaction_id": "t3", "transaction_type": "rebate", "amount": 10.0},
            ],
        });
        let answer = eliminations(&payload).expect("eliminations");
        assert_eq!(answer["total_eliminations"], "1260.75");
        assert_eq!(answer["revenue_eliminations"], "1000.50");
        assert_eq!(answer["intercompany_dividends"], "250.25");
        assert_eq!(
            answer["unmatched_transactions"].as_array().unwrap().len(),
            1
        );
    }

    #[test]
    fn the_outside_share_is_of_the_figures_sent_and_unknown_without_them() {
        let sent = json!({"profit": "400000", "equity": "1200000", "nci_fair_value": "500000"});
        let answer = nci(&group(sent, 60, 40)).expect("nci");
        let detail = &answer["subsidiary_nci_details"]["s1"];
        assert_eq!(detail["nci_profit_share"], "160000.00");
        assert_eq!(detail["nci_equity_share"], "480000.00");
        assert_eq!(detail["nci_fair_value_adjustment"], "20000.00");
        assert_eq!(answer["total_nci_equity"], "480000.00");
        assert_eq!(answer["missing_figures"], json!([]));

        let answer = nci(&group(json!({"profit": 100}), 60, 40)).expect("nci");
        assert_eq!(answer["total_nci_profit"], "40.00");
        assert_eq!(answer["total_nci_equity"], Value::Null);
        assert_eq!(
            answer["missing_figures"],
            json!([{"company": "s1", "figure": "equity"}])
        );
    }

    #[test]
    fn the_outside_percentage_is_what_the_group_does_not_own_and_is_never_guessed() {
        let mut payload = group(json!({"profit": 100, "equity": 1000}), 75, 0);
        let sub = payload["subsidiaries"][0].as_object_mut().unwrap();
        sub.remove("non_controlling_interests_percentage");
        let answer = nci(&payload).expect("nci");
        assert_eq!(answer["total_nci_profit"], "25.00");
        let sub = payload["subsidiaries"][0].as_object_mut().unwrap();
        sub.remove("ownership_percentage");
        assert!(nci(&payload).is_err());
    }

    #[test]
    fn goodwill_is_what_was_paid_above_the_net_assets() {
        let sent = json!({"consideration_transferred": "900000.10", "fair_value_nci": "200000",
                          "net_identifiable_assets": "1000000"});
        let answer = goodwill_on_acquisition(&group(sent, 80, 20)).expect("goodwill");
        assert_eq!(answer["total_goodwill"], "100000.10");
        assert_eq!(answer["impairment_test_required"], json!(true));
    }

    #[test]
    fn goodwill_without_the_price_paid_is_unknown_and_not_a_guess() {
        let sent = json!({"net_identifiable_assets": "1000000"});
        let answer = goodwill_on_acquisition(&group(sent, 100, 0)).expect("goodwill");
        assert_eq!(answer["acquisitions"][0]["goodwill"], Value::Null);
        assert_eq!(answer["acquisitions"][0]["bargain_purchase"], Value::Null);
        assert_eq!(answer["total_goodwill"], Value::Null);
        assert_eq!(answer["impairment_test_required"], Value::Null);
        assert_eq!(
            answer["missing_figures"],
            json!([{"company": "s1", "figure": "consideration_transferred"}])
        );
    }

    #[test]
    fn a_bargain_purchase_is_flagged_and_not_recognised() {
        let sent =
            json!({"consideration_transferred": "3000000", "net_identifiable_assets": "4500000"});
        let answer = goodwill_on_acquisition(&group(sent, 100, 0)).expect("goodwill");
        assert_eq!(answer["acquisitions"][0]["goodwill"], "0.00");
        assert_eq!(answer["acquisitions"][0]["bargain_purchase"], json!(true));
        assert_eq!(answer["impairment_test_required"], json!(false));
    }

    fn translation() -> Value {
        json!({
            "parent_id": "p1",
            "local_currency": "ZWL",
            "reporting_currency": "USD",
            "exchange_rates": { "ZWL": "0.5" },
            "balances": { "cash": 1000, "equity": 4000 },
        })
    }

    #[test]
    fn the_translation_adjustment_is_the_change_of_the_rate_on_the_equity() {
        let mut payload = translation();
        payload["previous_exchange_rates"] = json!({"ZWL": "0.6"});
        payload["opening_translation_adjustment"] = json!("-50");
        let answer = currency_translation(&payload).expect("translation");
        assert_eq!(answer["translated_balances"]["cash"], "500.00");
        assert_eq!(answer["translated_balances"]["equity"], "2000.00");
        // 4,000 at 0.5 is 2,000; at 0.6 it was 2,400
        assert_eq!(answer["translation_adjustment"], "-400.00");
        assert_eq!(answer["cumulative_translation_adjustment"], "-450.00");
    }

    #[test]
    fn without_the_earlier_rate_the_adjustment_is_unknown_and_without_a_rate_it_is_refused() {
        let mut payload = translation();
        let answer = currency_translation(&payload).expect("translation");
        assert_eq!(answer["translated_balances"]["cash"], "500.00");
        assert_eq!(answer["translation_adjustment"], Value::Null);
        assert_eq!(answer["cumulative_translation_adjustment"], Value::Null);

        payload["exchange_rates"] = json!({});
        assert!(currency_translation(&payload).is_err());
        payload["exchange_rates"] = json!({"ZWL": 0});
        assert!(currency_translation(&payload).is_err());
    }

    #[test]
    fn a_check_says_what_it_found_and_a_rule_that_was_not_checked_did_not_pass() {
        let mut payload = json!({
            "parent_id": "p1", "period": "2026",
            "total_assets": "100.00", "total_liabilities": "60", "total_equity": "40",
            "intercompany_remaining": 0,
        });
        let answer = validate(&payload).expect("validate");
        assert_eq!(answer["is_valid"], json!(true));

        payload["total_equity"] = json!("39.99");
        let answer = validate(&payload).expect("validate");
        assert_eq!(answer["is_valid"], json!(false));
        assert_eq!(answer["validation_results"][0]["status"], "failed");
        assert_eq!(answer["errors"].as_array().unwrap().len(), 1);

        let named =
            json!({"parent_id": "p1", "period": "2026", "validation_rules": ["trial_balance"]});
        let answer = validate(&named).expect("validate");
        assert_eq!(answer["is_valid"], json!(false));
        assert_eq!(answer["validation_results"][0]["rule"], "trial_balance");
        for result in answer["validation_results"].as_array().unwrap() {
            assert_eq!(result["status"], "not_checked");
        }
    }
}
