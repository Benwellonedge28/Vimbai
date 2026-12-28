#![forbid(unsafe_code)]
//! Property that is held to be let or to grow in value (IAS 40).
//!
//! A company chooses one of two ways for all of it. By fair value a property is worth what it would be sold for, and what
//! that changes by is profit or loss. By cost it is written off over its life.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    as_sent, from_zero_to, not_below_zero, percent, read, text, text_or_null,
};
use vimbai_common::Money;

fn all(amounts: &[Money]) -> Money {
    Money::sum(amounts)
}

#[derive(Debug, Clone, Deserialize)]
struct Valued {
    property_id: String,
    #[serde(default)]
    property_name: String,
    fair_value_last_reporting: Money,
    #[serde(default)]
    additions: Money,
    /// What the books said of the parts that were sold.
    #[serde(default)]
    disposals: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct ByFairValue {
    company_id: String,
    #[serde(default)]
    reporting_date: String,
    #[serde(default)]
    properties: Vec<Valued>,
    #[serde(default)]
    current_fair_values: BTreeMap<String, Money>,
    #[serde(default)]
    rental_income: Money,
    #[serde(default, alias = "operating_expenses")]
    direct_operating_expenses: Money,
}

/// What each property is worth now, and what that is more or less than before.
///
/// The change is profit or loss (IAS 40.35). Until 2026-12-27 it was left out of the profit and shown in other
/// comprehensive income. The rent and the costs are shared by what the properties were worth before, or are worth now when
/// they are all new, and the shares come to the whole.
pub fn fair_value_model_from_json(payload: &Value) -> Result<Value, String> {
    let sent: ByFairValue = read(payload)?;
    let mut now = Vec::with_capacity(sent.properties.len());
    for property in &sent.properties {
        let value = sent
            .current_fair_values
            .get(&property.property_id)
            .ok_or_else(|| format!("current_fair_values: {} is needed", property.property_id))?;
        not_below_zero(value, &property.property_id)?;
        not_below_zero(&property.fair_value_last_reporting, &property.property_id)?;
        now.push(value.clone());
    }
    let before: Vec<Money> = sent
        .properties
        .iter()
        .map(|property| property.fair_value_last_reporting.clone())
        .collect();
    let by = if all(&before).is_zero() {
        &now
    } else {
        &before
    };
    let share = |amount: &Money| {
        if all(by).is_zero() {
            vec![Money::zero(); by.len()]
        } else {
            amount.allocate(by, 2)
        }
    };
    let (rents, costs) = (
        share(&sent.rental_income),
        share(&sent.direct_operating_expenses),
    );

    let mut gains = Money::zero();
    let mut rows = Vec::with_capacity(now.len());
    for (at, property) in sent.properties.iter().enumerate() {
        let gain = now[at]
            .minus(&before[at])
            .minus(&property.additions)
            .plus(&property.disposals);
        gains = gains.plus(&gain);
        rows.push(json!({
            "property_id": property.property_id,
            "property_name": property.property_name,
            "opening_fair_value": text(&before[at], 2),
            "additions": text(&property.additions, 2),
            "disposals": text(&property.disposals, 2),
            "fair_value_gain_loss": text(&gain, 2),
            "closing_fair_value": text(&now[at], 2),
            "rental_income": text(&rents[at], 2),
            "direct_expenses": text(&costs[at], 2),
            "net_income": text(&rents[at].minus(&costs[at]), 2),
        }));
    }
    Ok(json!({
        "company_id": sent.company_id,
        "reporting_date": sent.reporting_date,
        "accounting_model": "fair_value",
        "fair_value_measurements": rows,
        "total_fair_value_or_carrying_amount": text(&all(&now), 2),
        "fair_value_gain_loss_in_statement_of_profit_or_loss": text(&gains, 2),
        "fair_value_gain_loss_in_oci": "0.00",
        "direct_expenses_including_depreciation": text(&sent.direct_operating_expenses, 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct AtCost {
    property_id: String,
    #[serde(default)]
    property_name: String,
    acquisition_cost: Money,
    #[serde(default)]
    residual_value: Money,
    useful_life_years: Option<i64>,
    /// What was written off before this period.
    accumulated_depreciation: Money,
    /// Only when it was sold in this period.
    disposal_proceeds: Option<Money>,
}

impl AtCost {
    /// This year's part of the cost, by the rate for all of them or by the life of this one. A life of 0 is land.
    fn charge(&self, rate: Option<&Money>) -> Result<Money, String> {
        not_below_zero(&self.accumulated_depreciation, "accumulated_depreciation")?;
        let to_charge = self.acquisition_cost.minus(&self.residual_value).max_zero();
        let left = to_charge.minus(&self.accumulated_depreciation).max_zero();
        let charge = match (rate, self.useful_life_years) {
            (Some(rate), _) => to_charge.times(rate),
            (None, Some(life)) if life >= 0 => to_charge.over(&Money::from_i64(life)),
            (None, Some(_)) => return Err("useful_life_years cannot be below zero".to_string()),
            (None, None) => {
                return Err("useful_life_years or a depreciation_rate is needed".to_string())
            }
        };
        Ok(charge.min(left).round(2))
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ByCost {
    company_id: String,
    #[serde(default)]
    reporting_date: String,
    #[serde(default)]
    properties: Vec<AtCost>,
    /// A part of one for each year, in place of the lives.
    depreciation_rate: Option<Money>,
}

/// What is left of the cost of each property after one more year.
///
/// One that was sold is no longer in the total. Until 2026-12-27 every property was taken to be two years old and sold for a
/// tenth more than it cost, whatever was asked.
pub fn cost_model_from_json(payload: &Value) -> Result<Value, String> {
    let sent: ByCost = read(payload)?;
    if let Some(rate) = &sent.depreciation_rate {
        from_zero_to(rate, 1, "depreciation_rate")?;
    }
    let (mut charged, mut carried) = (Money::zero(), Money::zero());
    let mut rows = Vec::with_capacity(sent.properties.len());
    for property in &sent.properties {
        let charge = property
            .charge(sent.depreciation_rate.as_ref())
            .map_err(|why| format!("{}: {why}", property.property_id))?;
        let accumulated = property.accumulated_depreciation.plus(&charge);
        let left = property.acquisition_cost.minus(&accumulated);
        charged = charged.plus(&charge);
        let gain = property
            .disposal_proceeds
            .as_ref()
            .map(|proceeds| proceeds.minus(&left));
        if gain.is_none() {
            carried = carried.plus(&left);
        }
        rows.push(json!({
            "property_id": property.property_id,
            "property_name": property.property_name,
            "cost": text(&property.acquisition_cost, 2),
            "accumulated_depreciation_opening": text(&property.accumulated_depreciation, 2),
            "depreciation_for_period": text(&charge, 2),
            "accumulated_depreciation_closing": text(&accumulated, 2),
            "disposal_proceeds": text_or_null(property.disposal_proceeds.as_ref(), 2),
            "gain_loss_on_disposal": text_or_null(gain.as_ref(), 2),
            "carrying_amount": text(&left, 2),
        }));
    }
    Ok(json!({
        "company_id": sent.company_id,
        "reporting_date": sent.reporting_date,
        "accounting_model": "cost",
        "cost_model_depreciations": rows,
        "total_fair_value_or_carrying_amount": text(&carried, 2),
        "fair_value_gain_loss_in_statement_of_profit_or_loss": "0.00",
        "fair_value_gain_loss_in_oci": "0.00",
        "direct_expenses_including_depreciation": text(&charged, 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Transfer {
    property_id: String,
    #[serde(default)]
    reason_for_transfer: String,
    carrying_amount: Money,
    fair_value: Money,
    /// `owner_occupied`, `inventory` or `investment`.
    model_from: String,
    model_to: String,
    /// `fair_value` or `cost`.
    #[serde(default)]
    accounting_model: String,
    #[serde(default)]
    transfer_date: String,
}

/// A property that is used for something else from now on (IAS 40.57 to 65).
///
/// By fair value it moves at what it is worth that day. What the business used itself takes a gain to other comprehensive
/// income and a loss to profit or loss; everything else goes to profit or loss. By cost nothing changes. A gain that takes
/// back an earlier loss, and a loss that takes back an earlier gain, are for the accountant.
pub fn transfer_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Transfer = read(payload)?;
    let kinds = ["owner_occupied", "inventory", "investment"];
    for kind in [&sent.model_from, &sent.model_to] {
        if !kinds.contains(&kind.as_str()) {
            return Err(format!(
                "'{kind}' is not a use: it is one of {}",
                kinds.join(", ")
            ));
        }
    }
    let to_investment = sent.model_to == "investment";
    if to_investment == (sent.model_from == "investment") {
        return Err("one side of the transfer has to be investment".to_string());
    }
    let moves = match sent.accounting_model.as_str() {
        "" | "fair_value" => true,
        "cost" => false,
        other => {
            return Err(format!(
                "accounting_model '{other}' is not fair_value or cost"
            ))
        }
    };
    let change = moves.then(|| sent.fair_value.minus(&sent.carrying_amount));
    let treatment = match &change {
        None => "carried on at cost: nothing changes",
        Some(change) if change.is_zero() => "nothing to recognize",
        Some(change) if !change.is_negative() && sent.model_from == "owner_occupied" => {
            "recognized in OCI"
        }
        Some(_) => "recognized in P&L",
    };
    let after = if moves {
        &sent.fair_value
    } else {
        &sent.carrying_amount
    };
    Ok(json!({
        "property_id": sent.property_id,
        "transfer_date": sent.transfer_date,
        "reason": sent.reason_for_transfer,
        "carrying_amount": text(&sent.carrying_amount, 2),
        "fair_value_at_transfer": moves.then(|| text(&sent.fair_value, 2)),
        "adjustment_to_property": text_or_null(change.as_ref(), 2),
        "carrying_amount_after": text(after, 2),
        "treatment": treatment,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Disclosed {
    property_id: String,
    fair_value_last_reporting: Option<Money>,
    /// 1 by the price of the very same thing, 2 by prices that can be seen, 3 by an estimate.
    fair_value_level: Option<u8>,
    #[serde(default)]
    valuation_technique: String,
    #[serde(default)]
    unobservable_inputs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Disclosure {
    #[serde(default)]
    properties: Vec<Disclosed>,
    #[serde(default)]
    current_fair_values: BTreeMap<String, Money>,
}

/// How far the values can be relied on (IFRS 13).
///
/// The level is how a value was found, so it has to be sent. Until 2026-12-27 it was guessed from the size: above ten
/// million was an estimate, and small ones were called prices of the very same thing.
pub fn disclosure_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Disclosure = read(payload)?;
    let mut levels = [(Money::zero(), 0), (Money::zero(), 0), (Money::zero(), 0)];
    let mut techniques = BTreeSet::new();
    let mut inputs = BTreeSet::new();
    let mut from_last_report = Vec::new();
    let mut missing = Vec::new();
    for property in &sent.properties {
        let id = &property.property_id;
        let value = match sent.current_fair_values.get(id) {
            Some(value) => value,
            None => {
                from_last_report.push(id);
                property
                    .fair_value_last_reporting
                    .as_ref()
                    .ok_or_else(|| format!("current_fair_values: {id} is needed"))?
            }
        };
        match property.fair_value_level {
            Some(level @ 1..=3) => {
                let (amount, count) = &mut levels[usize::from(level) - 1];
                *amount = amount.plus(value);
                *count += 1;
                if level == 3 && property.unobservable_inputs.is_empty() {
                    missing.push(format!("{id}: unobservable_inputs"));
                }
            }
            Some(_) => return Err(format!("{id}: fair_value_level is 1, 2 or 3")),
            None => missing.push(format!("{id}: fair_value_level")),
        }
        if property.valuation_technique.is_empty() {
            missing.push(format!("{id}: valuation_technique"));
        } else {
            techniques.insert(property.valuation_technique.as_str());
        }
        inputs.extend(property.unobservable_inputs.iter());
    }
    let techniques: Vec<&str> = techniques.into_iter().collect();
    Ok(json!({
        "total_properties": sent.properties.len(),
        "level_1_fair_value": text(&levels[0].0, 2),
        "level_2_fair_value": text(&levels[1].0, 2),
        "level_3_fair_value": text(&levels[2].0, 2),
        "level_1_count": levels[0].1,
        "level_2_count": levels[1].1,
        "level_3_count": levels[2].1,
        "valuation_technique": (!techniques.is_empty()).then(|| techniques.join(", ")),
        "significant_unobservable_inputs": inputs,
        "valued_at_last_report": from_last_report,
        "missing_figures": missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Yields {
    rental_income_annual: Money,
    current_fair_value: Money,
    operating_expenses_annual: Option<Money>,
    /// In hundredths: 8 is eight percent.
    capitalization_rate: Option<Money>,
    previous_fair_value: Option<Money>,
}

/// What a property earns for what it is worth, in hundredths.
///
/// What it should be worth is what is left of the rent, over the rate buyers ask for. Until 2026-12-27 the costs were taken
/// to be three tenths of the rent, and `capital_growth` was the distance from that value and no growth.
pub fn yields_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Yields = read(payload)?;
    let value = &sent.current_fair_value;
    let net = sent
        .operating_expenses_annual
        .as_ref()
        .map(|costs| sent.rental_income_annual.minus(costs));
    let implied = match (&net, &sent.capitalization_rate) {
        (Some(net), Some(rate)) => percent(net, rate),
        _ => None,
    };
    let above = |base: Option<&Money>| base.and_then(|base| percent(&value.minus(base), base));
    let missing: Vec<&str> = [
        ("operating_expenses_annual", net.is_none()),
        ("capitalization_rate", sent.capitalization_rate.is_none()),
        ("previous_fair_value", sent.previous_fair_value.is_none()),
    ]
    .into_iter()
    .filter_map(|(name, gone)| gone.then_some(name))
    .collect();
    Ok(json!({
        "rental_income_annual": text(&sent.rental_income_annual, 2),
        "current_fair_value": text(value, 2),
        "net_income_annual": text_or_null(net.as_ref(), 2),
        "gross_yield": text_or_null(percent(&sent.rental_income_annual, value).as_ref(), 2),
        "net_yield": text_or_null(net.as_ref().and_then(|net| percent(net, value)).as_ref(), 2),
        "capitalization_rate": sent.capitalization_rate.as_ref().map(as_sent),
        "market_value_implied": text_or_null(implied.as_ref(), 2),
        "above_implied_value": text_or_null(above(implied.as_ref()).as_ref(), 2),
        "capital_growth": text_or_null(above(sent.previous_fair_value.as_ref()).as_ref(), 2),
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_value(properties: Value, now: Value) -> Result<Value, String> {
        fair_value_model_from_json(&json!({
            "company_id": "c", "properties": properties, "current_fair_values": now, "rental_income": 800,
            "operating_expenses": 100
        }))
    }

    #[test]
    fn a_change_in_value_is_profit_or_loss() {
        let answer = by_value(
            json!([
                {"property_id": "a", "fair_value_last_reporting": 1000},
                {"property_id": "b", "fair_value_last_reporting": 3000, "additions": 50, "disposals": 200}
            ]),
            json!({"a": 1200, "b": 3100}),
        )
        .unwrap();
        let rows = &answer["fair_value_measurements"];
        assert_eq!(rows[0]["fair_value_gain_loss"], json!("200.00"));
        assert_eq!(rows[1]["fair_value_gain_loss"], json!("250.00"));
        assert_eq!(
            answer["fair_value_gain_loss_in_statement_of_profit_or_loss"],
            json!("450.00")
        );
        assert_eq!(answer["fair_value_gain_loss_in_oci"], json!("0.00"));
        assert_eq!(
            answer["total_fair_value_or_carrying_amount"],
            json!("4300.00")
        );
        assert_eq!(rows[1]["rental_income"], json!("600.00"));
        assert_eq!(rows[1]["net_income"], json!("525.00"));
    }

    #[test]
    fn the_shares_of_the_rent_come_to_the_rent() {
        let three = json!([
            {"property_id": "a", "fair_value_last_reporting": 0}, {"property_id": "b", "fair_value_last_reporting": 0},
            {"property_id": "c", "fair_value_last_reporting": 0}
        ]);
        let answer = by_value(three, json!({"a": 1, "b": 1, "c": 1})).unwrap();
        let rows = &answer["fair_value_measurements"];
        assert_eq!(rows[0]["direct_expenses"], json!("33.34"));
        assert_eq!(rows[2]["direct_expenses"], json!("33.33"));
    }

    #[test]
    fn a_property_nobody_valued_is_named() {
        let why = by_value(
            json!([{"property_id": "a", "fair_value_last_reporting": 1}]),
            json!({}),
        )
        .unwrap_err();
        assert!(why.contains("a is needed"), "{why}");
    }

    fn at_cost(change: Value, rate: Value) -> Result<Value, String> {
        let mut property = json!({
            "property_id": "a", "acquisition_cost": 100000, "useful_life_years": 50, "accumulated_depreciation": 6000
        });
        for (name, value) in change.as_object().unwrap() {
            property[name] = value.clone();
        }
        cost_model_from_json(
            &json!({"company_id": "c", "properties": [property], "depreciation_rate": rate}),
        )
    }

    #[test]
    fn one_more_year_comes_off_the_cost() {
        let answer = at_cost(json!({}), Value::Null).unwrap();
        let row = &answer["cost_model_depreciations"][0];
        assert_eq!(row["depreciation_for_period"], json!("2000.00"));
        assert_eq!(row["accumulated_depreciation_closing"], json!("8000.00"));
        assert_eq!(row["carrying_amount"], json!("92000.00"));
        assert_eq!(row["gain_loss_on_disposal"], Value::Null);
        assert_eq!(
            answer["total_fair_value_or_carrying_amount"],
            json!("92000.00")
        );
        let by_rate = at_cost(json!({}), json!("0.03")).unwrap();
        assert_eq!(
            by_rate["direct_expenses_including_depreciation"],
            json!("3000.00")
        );
    }

    #[test]
    fn only_what_was_sold_has_a_gain() {
        let answer = at_cost(json!({"disposal_proceeds": 90000}), Value::Null).unwrap();
        assert_eq!(
            answer["cost_model_depreciations"][0]["gain_loss_on_disposal"],
            json!("-2000.00")
        );
        assert_eq!(answer["total_fair_value_or_carrying_amount"], json!("0.00"));
    }

    #[test]
    fn a_property_is_never_written_off_twice_and_land_never() {
        let done = at_cost(json!({"accumulated_depreciation": 99500}), Value::Null).unwrap();
        assert_eq!(
            done["direct_expenses_including_depreciation"],
            json!("500.00")
        );
        let land = at_cost(json!({"useful_life_years": 0}), Value::Null).unwrap();
        assert_eq!(
            land["direct_expenses_including_depreciation"],
            json!("0.00")
        );
        assert!(at_cost(json!({"useful_life_years": null}), Value::Null).is_err());
        assert!(at_cost(json!({"accumulated_depreciation": null}), Value::Null).is_err());
    }

    fn moved(from: &str, to: &str, value: i64, model: &str) -> Result<Value, String> {
        transfer_from_json(&json!({
            "property_id": "a", "carrying_amount": 1000, "fair_value": value, "model_from": from, "model_to": to,
            "accounting_model": model
        }))
    }

    #[test]
    fn where_the_change_goes_depends_on_what_the_property_was() {
        let up = moved("owner_occupied", "investment", 1500, "").unwrap();
        assert_eq!(up["adjustment_to_property"], json!("500.00"));
        assert_eq!(up["treatment"], json!("recognized in OCI"));
        let treated = |from: &str, to: &str, value: i64| {
            moved(from, to, value, "").unwrap()["treatment"].clone()
        };
        assert_eq!(
            treated("owner_occupied", "investment", 900),
            json!("recognized in P&L")
        );
        assert_eq!(
            treated("inventory", "investment", 1500),
            json!("recognized in P&L")
        );
        assert_eq!(
            treated("owner_occupied", "investment", 1000),
            json!("nothing to recognize")
        );
    }

    #[test]
    fn a_property_that_leaves_does_so_at_what_it_is_worth() {
        let answer = moved("investment", "owner_occupied", 1200, "fair_value").unwrap();
        assert_eq!(answer["carrying_amount_after"], json!("1200.00"));
        assert_eq!(answer["treatment"], json!("recognized in P&L"));
        let at_cost = moved("investment", "owner_occupied", 1200, "cost").unwrap();
        assert_eq!(at_cost["carrying_amount_after"], json!("1000.00"));
        assert_eq!(at_cost["adjustment_to_property"], Value::Null);
    }

    #[test]
    fn a_transfer_that_is_none_is_refused() {
        assert!(moved("investment", "investment", 1, "").is_err());
        assert!(moved("owner_occupied", "inventory", 1, "").is_err());
        assert!(moved("home", "investment", 1, "").is_err());
        assert!(moved("inventory", "investment", 1, "market").is_err());
    }

    #[test]
    fn the_level_is_how_a_value_was_found_and_not_its_size() {
        let answer = disclosure_from_json(&json!({
            "properties": [
                {"property_id": "a", "fair_value_last_reporting": 20000000, "fair_value_level": 2, "valuation_technique": "Prices nearby"},
                {"property_id": "b", "fair_value_level": 3, "valuation_technique": "Rent to come", "unobservable_inputs": ["growth"]},
                {"property_id": "c", "fair_value_last_reporting": 5}
            ],
            "current_fair_values": {"b": 900}
        }))
        .unwrap();
        assert_eq!(answer["level_2_fair_value"], json!("20000000.00"));
        assert_eq!(answer["level_3_fair_value"], json!("900.00"));
        assert_eq!(answer["level_1_count"], json!(0));
        assert_eq!(
            answer["valuation_technique"],
            json!("Prices nearby, Rent to come")
        );
        assert_eq!(answer["significant_unobservable_inputs"], json!(["growth"]));
        assert_eq!(answer["valued_at_last_report"], json!(["a", "c"]));
        assert_eq!(
            answer["missing_figures"],
            json!(["c: fair_value_level", "c: valuation_technique"])
        );
    }

    #[test]
    fn what_a_property_earns_for_what_it_is_worth() {
        let answer = yields_from_json(&json!({
            "rental_income_annual": 120000, "operating_expenses_annual": 20000, "current_fair_value": 2000000,
            "capitalization_rate": 8, "previous_fair_value": 1600000
        }))
        .unwrap();
        assert_eq!(answer["gross_yield"], json!("6.00"));
        assert_eq!(answer["net_yield"], json!("5.00"));
        assert_eq!(answer["market_value_implied"], json!("1250000.00"));
        assert_eq!(answer["above_implied_value"], json!("60.00"));
        assert_eq!(answer["capital_growth"], json!("25.00"));
    }

    #[test]
    fn costs_nobody_sent_are_not_guessed() {
        let answer =
            yields_from_json(&json!({"rental_income_annual": 1, "current_fair_value": 0})).unwrap();
        assert_eq!(answer["gross_yield"], Value::Null);
        assert_eq!(answer["net_yield"], Value::Null);
        assert_eq!(
            answer["missing_figures"][0],
            json!("operating_expenses_annual")
        );
    }
}
