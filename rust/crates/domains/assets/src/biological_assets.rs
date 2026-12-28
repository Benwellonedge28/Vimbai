#![forbid(unsafe_code)]
//! Living animals and growing plants (IAS 41): worth what they would be sold for, less what selling costs.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, from_zero_to, not_below_zero, read, text, text_or_null};
use vimbai_common::Money;

#[derive(Debug, Clone, Deserialize)]
struct Living {
    asset_id: String,
    #[serde(default)]
    asset_name: String,
    #[serde(default)]
    asset_category: String,
    quantity: Money,
    #[serde(default)]
    unit: String,
    age_years: Option<Money>,
    #[serde(default)]
    maturity_status: String,
    #[serde(default)]
    location: String,
    market_price_per_unit: Option<Money>,
    /// A part of one of the price: 0.05 is five hundredths.
    costs_to_sell_percentage: Option<Money>,
    fair_value_level: Option<u8>,
}

#[derive(Debug, Clone, Deserialize)]
struct Change {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    quantity_change: Money,
    fair_value_change: Money,
    #[serde(default)]
    costs_incurred: Money,
    /// What one was worth, to tell growth from a change in price.
    fair_value_per_unit: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct Harvest {
    quantity_harvested: Money,
    selling_price_per_unit: Money,
    #[serde(default)]
    costs_to_sell: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    #[serde(default)]
    reporting_date: String,
    #[serde(default)]
    assets: Vec<Living>,
    #[serde(default)]
    transformations: Vec<Change>,
    #[serde(default)]
    harvests: Vec<Harvest>,
}

/// What a herd or a crop is worth, what that changed by, and what was harvested.
///
/// The price and the cost of selling have to be sent. Without them the value is null and named, and there is no total.
/// Every change is profit or loss (IAS 41.26). Until 2026-12-27 a mature animal was worth 5,000 whatever it was, selling
/// cost five hundredths, and growth was left out of the profit.
pub fn measure_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    let mut ages: BTreeMap<&str, usize> = BTreeMap::new();
    let mut missing = Vec::new();
    let mut whole = Money::zero();
    let mut rows = Vec::with_capacity(sent.assets.len());
    for asset in &sent.assets {
        *ages.entry(&asset.maturity_status).or_insert(0) += 1;
        let id = &asset.asset_id;
        not_below_zero(&asset.quantity, id)?;
        if asset.market_price_per_unit.is_none() {
            missing.push(format!("{id}: market_price_per_unit"));
        }
        match &asset.costs_to_sell_percentage {
            Some(part) => from_zero_to(part, 1, id)?,
            None => missing.push(format!("{id}: costs_to_sell_percentage")),
        }
        let price = asset.market_price_per_unit.as_ref();
        let cost = price
            .zip(asset.costs_to_sell_percentage.as_ref())
            .map(|(price, part)| price.times(part));
        let each = price
            .zip(cost.as_ref())
            .map(|(price, cost)| price.minus(cost));
        let value = each
            .as_ref()
            .map(|each| each.times(&asset.quantity).round(2));
        whole = whole.plus(&value.clone().unwrap_or_default());
        rows.push(json!({
            "asset_id": id,
            "asset_name": asset.asset_name,
            "category": asset.asset_category,
            "quantity": asset.quantity.to_every_place(),
            "unit": asset.unit,
            "age": asset.age_years.as_ref().map(Money::to_every_place),
            "maturity": asset.maturity_status,
            "market_price_per_unit": price.map(as_sent),
            "estimated_costs_to_sell": text_or_null(cost.map(|cost| cost.times(&asset.quantity)).as_ref(), 2),
            "fair_value_per_unit": text_or_null(each.as_ref(), 2),
            "total_fair_value": text_or_null(value.as_ref(), 2),
        }));
    }
    let whole = missing.is_empty().then_some(whole);

    let mut changed = Money::zero();
    let mut changes = Vec::with_capacity(sent.transformations.len());
    for change in &sent.transformations {
        let grown = change
            .fair_value_per_unit
            .as_ref()
            .map(|each| each.times(&change.quantity_change));
        let price = grown
            .as_ref()
            .map(|grown| change.fair_value_change.minus(grown));
        if grown.is_none() {
            missing.push(format!("{}: fair_value_per_unit", change.asset_id));
        }
        changed = changed.plus(&change.fair_value_change);
        changes.push(json!({
            "asset_id": change.asset_id,
            "physical_change": text_or_null(grown.as_ref(), 2),
            "price_change": text_or_null(price.as_ref(), 2),
            "cost_change": text(&change.costs_incurred.negate(), 2),
            "total_gain_loss": text(&change.fair_value_change, 2),
            "recognized_in_pnl": text(&change.fair_value_change, 2),
            "recognized_in_oci": "0.00",
        }));
    }

    let sold: Vec<Money> = sent
        .harvests
        .iter()
        .map(|harvest| {
            harvest
                .quantity_harvested
                .times(&harvest.selling_price_per_unit)
        })
        .collect();
    let sold = Money::sum(&sold);
    let selling = Money::sum(sent.harvests.iter().map(|harvest| &harvest.costs_to_sell));
    Ok(json!({
        "company_id": sent.company_id,
        "reporting_date": sent.reporting_date,
        "maturity_analysis": ages,
        "fair_value_measurements": rows,
        "gain_loss_breakdown": changes,
        "total_biological_assets": text_or_null(whole.as_ref(), 2),
        "biological_asset_change": text(&changed, 2),
        "harvested_amount": text(&sold, 2),
        // what was harvested starts in the stock at what it sells for, less what selling costs (IAS 41.13)
        "agricultural_produce_amount": text(&sold.minus(&selling), 2),
        "costs_to_sell_total": text(&selling, 2),
        "missing_figures": missing,
    }))
}

/// What a quantity is worth at a price, and what selling it costs.
fn less_selling(price: &Money, quantity: &Money, part: &Money) -> Result<(Money, Money), String> {
    not_below_zero(quantity, "asset_quantity")?;
    from_zero_to(part, 1, "costs_to_sell_percentage")?;
    let gross = price.times(quantity);
    let cost = gross.times(part).round(2);
    Ok((gross.minus(&cost), cost))
}

#[derive(Debug, Clone, Deserialize)]
struct Quoted {
    asset_quantity: Money,
    quoted_price_per_unit: Money,
    costs_to_sell_percentage: Money,
}

/// By the price of the very same thing in a market.
pub fn level1_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Quoted = read(payload)?;
    let price = &sent.quoted_price_per_unit;
    let part = &sent.costs_to_sell_percentage;
    let (value, cost) = less_selling(price, &sent.asset_quantity, part)?;
    Ok(json!({
        "level": 1,
        "measurement_technique": "Quoted price in active market",
        "asset_quantity": sent.asset_quantity.to_every_place(),
        "quoted_price_per_unit": as_sent(price),
        "costs_to_sell": text(&cost, 2),
        "fair_value": text(&value, 2),
        "fair_value_per_unit": text(&price.minus(&price.times(part)), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Similar {
    asset_quantity: Money,
    market_price_similar: Money,
    /// What the price is multiplied by: 0.9 is a tenth less.
    adjustment_factor: Money,
    costs_to_sell_percentage: Money,
}

/// By the price of something like it.
pub fn level2_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Similar = read(payload)?;
    not_below_zero(&sent.adjustment_factor, "adjustment_factor")?;
    let price = sent.market_price_similar.times(&sent.adjustment_factor);
    let (value, cost) = less_selling(&price, &sent.asset_quantity, &sent.costs_to_sell_percentage)?;
    Ok(json!({
        "level": 2,
        "measurement_technique": "Market-comparable prices",
        "asset_quantity": sent.asset_quantity.to_every_place(),
        "market_price_similar": as_sent(&sent.market_price_similar),
        "adjustment_factor": sent.adjustment_factor.to_every_place(),
        "adjusted_price": text(&price, 2),
        "costs_to_sell": text(&cost, 2),
        "fair_value": text(&value, 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Estimated {
    present_value_fcfe: Money,
    #[serde(default)]
    terminal_value: Money,
    #[serde(default)]
    costs_to_sell: Money,
    discount_rate: Option<Money>,
}

/// By what it is expected to bring in. The amounts are worth today what they say, so the rate is only shown.
pub fn level3_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Estimated = read(payload)?;
    let value = sent
        .present_value_fcfe
        .plus(&sent.terminal_value)
        .minus(&sent.costs_to_sell);
    Ok(json!({
        "level": 3,
        "measurement_technique": "Discounted cash flows",
        "present_value_fcfe": as_sent(&sent.present_value_fcfe),
        "terminal_value": as_sent(&sent.terminal_value),
        "costs_to_sell": as_sent(&sent.costs_to_sell),
        "fair_value": as_sent(&value),
        "discount_rate": sent.discount_rate.as_ref().map(Money::to_every_place),
        "key_unobservable_inputs": ["cash flow projections", "terminal growth rate", "discount rate"],
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Purpose {
    #[serde(default)]
    purpose: String,
    #[serde(default)]
    harvesting_intent: String,
    #[serde(default)]
    historical_use: String,
    /// `plant` or `animal`.
    #[serde(default)]
    kind: String,
}

/// Something that is sold or harvested whole, or something that bears again and again.
///
/// A plant that bears, such as a tree, is written off like a machine (IAS 16); its fruit is not.
pub fn biological_classify_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Purpose = read(payload)?;
    let fair = "Recognized at fair value less costs to sell";
    let consumable = sent.purpose == "sale"
        || sent.harvesting_intent == "harvest"
        || sent.historical_use == "harvest";
    let (classification, description, treatment) = if consumable {
        (
            "consumable",
            "Biological asset to be harvested as agricultural produce or sold as biological asset",
            fair,
        )
    } else {
        (
            "bearer",
            "Biological asset used to produce agricultural produce over multiple periods",
            match sent.kind.as_str() {
                "animal" => fair,
                "plant" => "Recognized at cost and written off over its life, as property, plant and equipment",
                "" => "An animal at fair value less costs to sell; a plant at cost, written off over its life",
                other => return Err(format!("kind '{other}' is not plant or animal")),
            },
        )
    };
    Ok(json!({
        "classification": classification,
        "description": description,
        "accounting_treatment": treatment,
    }))
}

const SECTIONS: [&str; 8] = [
    "Nature of activities",
    "Measurement basis (fair value less costs to sell)",
    "Financial risk management",
    "Quantitative disclosures by category",
    "Quantitative disclosures by location",
    "Gains/losses on fair value changes",
    "New assets acquired/developed",
    "Assets sold or harvested",
];

#[derive(Debug, Clone, Deserialize)]
struct Disclosure {
    #[serde(default)]
    assets: Vec<Living>,
    #[serde(default)]
    reporting_date: String,
}

/// What a report has to say. How each value was found has to be sent; until 2026-12-27 all of them were called estimates.
pub fn disclosure_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Disclosure = read(payload)?;
    let mut by_category: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_location: BTreeMap<&str, usize> = BTreeMap::new();
    let mut levels = [0; 3];
    let mut missing = Vec::new();
    for asset in &sent.assets {
        *by_category.entry(&asset.asset_category).or_insert(0) += 1;
        *by_location.entry(&asset.location).or_insert(0) += 1;
        match asset.fair_value_level {
            Some(level @ 1..=3) => levels[usize::from(level) - 1] += 1,
            Some(_) => return Err(format!("{}: fair_value_level is 1, 2 or 3", asset.asset_id)),
            None => missing.push(format!("{}: fair_value_level", asset.asset_id)),
        }
    }
    Ok(json!({
        "reporting_date": sent.reporting_date,
        "disclosure_sections": SECTIONS,
        "assets_by_category": by_category,
        "assets_by_location": by_location,
        "fair_value_hierarchy_required": true,
        "level_1_assets": levels[0],
        "level_2_assets": levels[1],
        "level_3_assets": levels[2],
        "missing_figures": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn herd(id: &str, quantity: &str, price: Value) -> Value {
        json!({
            "asset_id": id, "asset_category": "bearer_biological", "quantity": quantity, "maturity_status": "mature",
            "location": "Farm A", "market_price_per_unit": price, "costs_to_sell_percentage": "0.05"
        })
    }

    #[test]
    fn a_herd_is_worth_its_price_less_what_selling_costs() {
        let answer = measure_from_json(&json!({
            "company_id": "c", "assets": [herd("cows", "10", json!(5000)), herd("hens", "100", json!("8.10"))]
        }))
        .unwrap();
        assert_eq!(answer["maturity_analysis"]["mature"], json!(2));
        let cows = &answer["fair_value_measurements"][0];
        assert_eq!(cows["fair_value_per_unit"], json!("4750.00"));
        assert_eq!(cows["estimated_costs_to_sell"], json!("2500.00"));
        assert_eq!(cows["total_fair_value"], json!("47500.00"));
        assert_eq!(answer["total_biological_assets"], json!("48269.50"));
    }

    #[test]
    fn a_price_nobody_sent_is_not_guessed() {
        let answer = measure_from_json(&json!({
            "company_id": "c", "assets": [herd("cows", "10", json!(5000)), herd("bees", "3", Value::Null)]
        }))
        .unwrap();
        assert_eq!(
            answer["fair_value_measurements"][1]["total_fair_value"],
            Value::Null
        );
        assert_eq!(answer["total_biological_assets"], Value::Null);
        assert_eq!(
            answer["missing_figures"],
            json!(["bees: market_price_per_unit"])
        );
    }

    #[test]
    fn growth_is_profit_and_is_told_from_the_price() {
        let answer = measure_from_json(&json!({"company_id": "c", "transformations": [
            {"asset_id": "cows", "quantity_change": 4, "fair_value_change": 3000, "costs_incurred": 200, "fair_value_per_unit": 500},
            {"asset_id": "hens", "quantity_change": 2, "fair_value_change": -100}
        ]}))
        .unwrap();
        let cows = &answer["gain_loss_breakdown"][0];
        assert_eq!(cows["physical_change"], json!("2000.00"));
        assert_eq!(cows["price_change"], json!("1000.00"));
        assert_eq!(cows["cost_change"], json!("-200.00"));
        assert_eq!(cows["recognized_in_pnl"], json!("3000.00"));
        assert_eq!(
            answer["gain_loss_breakdown"][1]["physical_change"],
            Value::Null
        );
        assert_eq!(answer["biological_asset_change"], json!("2900.00"));
    }

    #[test]
    fn a_harvest_starts_in_the_stock_without_the_cost_of_selling() {
        let answer = measure_from_json(&json!({"company_id": "c", "harvests": [
            {"quantity_harvested": 500, "selling_price_per_unit": "12.50", "costs_to_sell": 300}
        ]}))
        .unwrap();
        assert_eq!(answer["harvested_amount"], json!("6250.00"));
        assert_eq!(answer["agricultural_produce_amount"], json!("5950.00"));
    }

    #[test]
    fn the_three_ways_to_find_a_value() {
        let one = level1_from_json(&json!({
            "asset_quantity": 100, "quoted_price_per_unit": "12.50", "costs_to_sell_percentage": 0.05
        }))
        .unwrap();
        assert_eq!(one["costs_to_sell"], json!("62.50"));
        assert_eq!(one["fair_value"], json!("1187.50"));
        let two = level2_from_json(&json!({
            "asset_quantity": 10, "market_price_similar": 1000, "adjustment_factor": 0.9, "costs_to_sell_percentage": 0.1
        }))
        .unwrap();
        assert_eq!(two["adjusted_price"], json!("900.00"));
        assert_eq!(two["fair_value"], json!("8100.00"));
        let three = level3_from_json(&json!({
            "present_value_fcfe": 90000, "terminal_value": 15000, "costs_to_sell": 500, "discount_rate": 0.12
        }))
        .unwrap();
        assert_eq!(three["fair_value"], json!("104500.00"));
        assert_eq!(three["discount_rate"], json!("0.12"));
    }

    #[test]
    fn a_figure_that_was_not_sent_or_cannot_be_is_refused() {
        let why = level2_from_json(&json!({
            "asset_quantity": 10, "market_price_similar": 1000, "costs_to_sell_percentage": 0.1
        }));
        assert!(why.unwrap_err().contains("adjustment_factor"));
        let part =
            json!({"asset_quantity": 1, "quoted_price_per_unit": 1, "costs_to_sell_percentage": 5});
        assert!(level1_from_json(&part).is_err());
    }

    #[test]
    fn a_plant_that_bears_is_written_off_and_an_animal_is_not() {
        let ask = |sent: Value| biological_classify_from_json(&sent).unwrap();
        assert_eq!(
            ask(json!({"purpose": "sale"}))["classification"],
            json!("consumable")
        );
        assert_eq!(
            ask(json!({"historical_use": "harvest"}))["classification"],
            json!("consumable")
        );
        let tree = ask(json!({"purpose": "fruit", "kind": "plant"}));
        assert_eq!(tree["classification"], json!("bearer"));
        assert!(tree["accounting_treatment"]
            .as_str()
            .unwrap()
            .contains("written off"));
        let cow = ask(json!({"purpose": "milk", "kind": "animal"}));
        assert!(cow["accounting_treatment"]
            .as_str()
            .unwrap()
            .contains("fair value"));
    }

    #[test]
    fn how_each_value_was_found_has_to_be_sent() {
        let mut cows = herd("cows", "1", json!(1));
        cows["fair_value_level"] = json!(1);
        let answer =
            disclosure_from_json(&json!({"assets": [cows, herd("hens", "1", json!(1))]})).unwrap();
        assert_eq!(answer["level_1_assets"], json!(1));
        assert_eq!(answer["level_3_assets"], json!(0));
        assert_eq!(answer["missing_figures"], json!(["hens: fair_value_level"]));
        assert_eq!(answer["assets_by_location"]["Farm A"], json!(2));
    }

    #[test]
    fn a_long_amount_keeps_every_digit() {
        let answer = measure_from_json(&json!({
            "company_id": "c", "assets": [herd("cows", "123456789012345678901.55", json!(5000))]
        }));
        assert_eq!(
            answer.unwrap()["total_biological_assets"],
            json!("586419747808641974782362.50")
        );
    }
}
