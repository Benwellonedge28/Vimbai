//! A report on a list of assets: what they cost, what is left on the books, and what they take each year.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, not_below_zero, ratio, read, text, text_or_null};
use vimbai_common::Money;

use crate::depreciation::Method;

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    asset_id: String,
    asset_name: String,
    category: String,
    purchase_cost: Money,
    salvage_value: Money,
    useful_life_years: i64,
    depreciation_method: String,
    accumulated_depreciation: Money,
}

impl Asset {
    fn book_value(&self) -> Money {
        self.purchase_cost.minus(&self.accumulated_depreciation)
    }

    /// What the next year takes, and the years left when they can be told.
    ///
    /// A life of 0 is land, which takes nothing. Nothing is taken below the salvage value.
    fn year(&self) -> Result<(Money, Option<Money>), String> {
        not_below_zero(&self.purchase_cost, "purchase_cost")?;
        not_below_zero(&self.salvage_value, "salvage_value")?;
        not_below_zero(&self.accumulated_depreciation, "accumulated_depreciation")?;
        if self.useful_life_years < 0 {
            return Err("useful_life_years cannot be below zero".to_string());
        }
        let life = Money::from_i64(self.useful_life_years);
        let left = self.book_value().minus(&self.salvage_value).max_zero();
        match Method::named(&self.depreciation_method)? {
            Method::StraightLine => {
                let each = self
                    .purchase_cost
                    .minus(&self.salvage_value)
                    .over(&life)
                    .max_zero();
                let years = ratio(&left, &each);
                Ok((each.min(left), years))
            }
            Method::DoubleDeclining => {
                let twice = self.book_value().times(&Money::from_i64(2)).over(&life);
                Ok((twice.max_zero().min(left), None))
            }
            Method::SumOfYears => Err(
                "the next year by sum_of_years needs the age of the asset: ask depreciation-method for its schedule"
                    .to_string(),
            ),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    company_id: String,
    assets: Vec<Asset>,
    capital_budget: Money,
}

/// Every asset has a line. Until 2026-12-27 only the first ten had one, each by straight line whatever its method was, and
/// one that was written off long ago still took its yearly amount.
///
/// What has to be replaced is taken to be a tenth of the cost, and what is for growth three tenths of the budget.
pub fn analyze_fixed_assets_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Request = read(payload)?;
    let cost = Money::sum(sent.assets.iter().map(|asset| &asset.purchase_cost));
    let accumulated = Money::sum(
        sent.assets
            .iter()
            .map(|asset| &asset.accumulated_depreciation),
    );
    if cost.is_zero() {
        return Err("register has no asset cost to analyse".to_string());
    }

    let mut lines = Vec::with_capacity(sent.assets.len());
    let mut kinds: Vec<(&str, Money, Money)> = Vec::new();
    for asset in &sent.assets {
        let (charge, years) = asset
            .year()
            .map_err(|why| format!("{}: {why}", asset.asset_id))?;
        lines.push(json!({
            "asset_id": asset.asset_id,
            "asset_name": asset.asset_name,
            "net_book_value": text(&asset.book_value(), 2),
            "remaining_life_years": text_or_null(years.as_ref(), 2),
            "annual_depreciation": text(&charge, 2),
        }));
        let at = kinds
            .iter()
            .position(|(name, _, _)| *name == asset.category)
            .unwrap_or_else(|| {
                kinds.push((&asset.category, Money::zero(), Money::zero()));
                kinds.len() - 1
            });
        kinds[at].1 = kinds[at].1.plus(&asset.purchase_cost);
        kinds[at].2 = kinds[at].2.plus(&asset.accumulated_depreciation);
    }
    let kinds: Vec<Value> = kinds
        .iter()
        .map(|(name, cost, accumulated)| {
            json!({
                "category": name,
                "total_cost": as_sent(cost),
                "accumulated_dep": as_sent(accumulated),
                "net_value": as_sent(&cost.minus(accumulated)),
            })
        })
        .collect();

    let tenths = |of: &Money, how_many: i64| {
        of.times(&Money::from_i64(how_many))
            .over(&Money::from_i64(10))
    };
    let mut recommendations = Vec::new();
    let written_off = sent
        .assets
        .iter()
        .filter(|asset| asset.useful_life_years > 0 && asset.book_value() <= asset.salvage_value)
        .count();
    if written_off > 0 {
        recommendations.push(format!(
            "{written_off} fully depreciated assets need replacement"
        ));
    }
    if accumulated > tenths(&cost, 7) {
        recommendations.push("High accumulated depreciation - plan for asset renewal".to_string());
    }
    Ok(json!({
        "company_id": sent.company_id,
        "asset_summary": {
            "total_assets": sent.assets.len(),
            "total_cost": as_sent(&cost),
            "net_book_value": as_sent(&cost.minus(&accumulated)),
        },
        "depreciation_schedule": lines,
        "asset_category_analysis": kinds,
        "capital_expenditure_plan": {
            "capital_budget": as_sent(&sent.capital_budget),
            "replacement_needs": text(&tenths(&cost, 1), 2),
            "expansion_allocations": text(&tenths(&sent.capital_budget, 3), 2),
        },
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: &str, kind: &str, cost: i64, salvage: i64, life: i64, accumulated: i64) -> Value {
        json!({
            "asset_id": id, "asset_name": id, "category": kind, "purchase_cost": cost, "salvage_value": salvage,
            "useful_life_years": life, "depreciation_method": "straight_line", "accumulated_depreciation": accumulated
        })
    }

    fn ask(assets: Vec<Value>) -> Result<Value, String> {
        analyze_fixed_assets_from_json(&json!({
            "company_id": "c", "capital_budget": 200000, "target_capitalization_rate": "0.4", "assets": assets
        }))
    }

    fn three() -> Vec<Value> {
        vec![
            asset("truck", "vehicle", 60_000, 6_000, 5, 36_000),
            asset("rig", "equipment", 30_000, 3_000, 10, 5_400),
            asset("old rig", "equipment", 10_000, 1_000, 5, 9_000),
        ]
    }

    #[test]
    fn a_report_on_three_assets() {
        let answer = ask(three()).unwrap();
        assert_eq!(answer["asset_summary"]["total_cost"], json!("100000.00"));
        assert_eq!(answer["asset_summary"]["net_book_value"], json!("49600.00"));
        let truck = &answer["depreciation_schedule"][0];
        assert_eq!(truck["annual_depreciation"], json!("10800.00"));
        assert_eq!(truck["remaining_life_years"], json!("1.67"));
        let kinds = &answer["asset_category_analysis"];
        assert_eq!(kinds[0]["category"], json!("vehicle"));
        assert_eq!(kinds[1]["net_value"], json!("25600.00"));
        let plan = &answer["capital_expenditure_plan"];
        assert_eq!(plan["replacement_needs"], json!("10000.00"));
        assert_eq!(plan["expansion_allocations"], json!("60000.00"));
        assert_eq!(
            answer["recommendations"],
            json!(["1 fully depreciated assets need replacement"])
        );
    }

    #[test]
    fn an_asset_that_is_written_off_takes_nothing() {
        let answer = ask(three()).unwrap();
        let old = &answer["depreciation_schedule"][2];
        assert_eq!(old["annual_depreciation"], json!("0.00"));
        assert_eq!(old["remaining_life_years"], json!("0.00"));
    }

    #[test]
    fn each_asset_goes_by_its_own_method() {
        let mut van = asset("van", "vehicle", 1000, 100, 5, 400);
        van["depreciation_method"] = json!("reducing_balance");
        let answer = ask(vec![van.clone(), asset("land", "land", 500, 0, 0, 0)]).unwrap();
        assert_eq!(
            answer["depreciation_schedule"][0]["annual_depreciation"],
            json!("240.00")
        );
        assert_eq!(
            answer["depreciation_schedule"][0]["remaining_life_years"],
            Value::Null
        );
        assert_eq!(
            answer["depreciation_schedule"][1]["annual_depreciation"],
            json!("0.00")
        );
        assert_eq!(answer["recommendations"], json!([]));
        van["depreciation_method"] = json!("guess");
        assert!(ask(vec![van]).unwrap_err().contains("van"));
    }

    #[test]
    fn every_asset_has_a_line() {
        let many = (0..15).map(|_| asset("a", "b", 10, 0, 5, 0)).collect();
        let answer = ask(many).unwrap();
        assert_eq!(
            answer["depreciation_schedule"].as_array().unwrap().len(),
            15
        );
    }

    #[test]
    fn mostly_written_off_asks_for_a_plan() {
        let answer = ask(vec![asset("a", "b", 100, 0, 5, 71)]).unwrap();
        assert!(answer["recommendations"][0]
            .as_str()
            .unwrap()
            .contains("renewal"));
    }

    #[test]
    fn a_list_without_any_cost_is_refused() {
        assert!(ask(Vec::new()).is_err());
    }
}
