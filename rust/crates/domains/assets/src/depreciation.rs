//! How an asset's cost is spread over the years it is used.
//!
//! One set of rules answers for one asset, for several, and for the short question the live calculator asks. What the
//! books charge each month is worked out by the register, from the method recorded on the asset.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{not_below_zero, read, text};
use vimbai_common::Money;
use vimbai_store::StoreError;

/// Nothing is used for longer, and a schedule has a line for every year.
const MOST_YEARS: i64 = 1200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    StraightLine,
    /// Twice the straight share, of what is left on the books.
    DoubleDeclining,
    SumOfYears,
}

impl Method {
    pub(crate) fn named(name: &str) -> Result<Self, String> {
        match name {
            // the register charges time_based by the day, which a schedule of whole years cannot show
            "straight_line" | "time_based" => Ok(Self::StraightLine),
            "declining_balance" | "double_declining" | "reducing_balance" => {
                Ok(Self::DoubleDeclining)
            }
            "sum_of_years" => Ok(Self::SumOfYears),
            _ => Err(format!(
                "Unknown depreciation method '{name}': use straight_line, time_based, declining_balance or sum_of_years"
            )),
        }
    }
}

/// What each year takes, before rounding. An asset is never taken below what it will be sold for.
///
/// Until 2026-12-27 the declining methods charged the first year's amount every year, so that an asset used for five years
/// was charged twice its cost.
fn yearly(method: Method, cost: &Money, salvage: &Money, life: i64) -> Result<Vec<Money>, String> {
    not_below_zero(cost, "cost")?;
    not_below_zero(salvage, "salvage value")?;
    if salvage > cost {
        return Err("the salvage value cannot be above the cost".to_string());
    }
    if !(1..=MOST_YEARS).contains(&life) {
        return Err(format!(
            "the useful life has to be from 1 to {MOST_YEARS} years"
        ));
    }
    let to_charge = cost.minus(salvage);
    let years = Money::from_i64(life);
    let digits = Money::from_i64(life * (life + 1) / 2);
    let mut left = cost.clone();
    Ok((1..=life)
        .map(|year| {
            let charge = match method {
                Method::StraightLine => to_charge.over(&years),
                Method::SumOfYears => to_charge
                    .times(&Money::from_i64(life - year + 1))
                    .over(&digits),
                Method::DoubleDeclining => left
                    .times(&Money::from_i64(2))
                    .over(&years)
                    .min(left.minus(salvage)),
            };
            left = left.minus(&charge);
            charge
        })
        .collect())
}

struct Year {
    charge: Money,
    accumulated: Money,
    book_value: Money,
}

/// The years in whole cents. What was charged so far is rounded, so the lines add up to it.
fn schedule(method: Method, cost: &Money, salvage: &Money, life: i64) -> Result<Vec<Year>, String> {
    let mut exact = Money::zero();
    let mut shown = Money::zero();
    Ok(yearly(method, cost, salvage, life)?
        .iter()
        .map(|charge| {
            exact = exact.plus(charge);
            let accumulated = exact.round(2);
            let charge = accumulated.minus(&shown);
            shown = accumulated.clone();
            Year {
                charge,
                book_value: cost.minus(&accumulated),
                accumulated,
            }
        })
        .collect())
}

fn lines(years: &[Year]) -> Vec<Value> {
    (1..)
        .zip(years)
        .map(|(year, line): (i64, &Year)| {
            json!({
                "year": year,
                "depreciation": text(&line.charge, 2),
                "accumulated": text(&line.accumulated, 2),
                "book_value": text(&line.book_value, 2),
            })
        })
        .collect()
}

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    asset_id: String,
    cost: Money,
    #[serde(default)]
    salvage: Money,
    useful_life_years: i64,
}

#[derive(Debug, Clone, Deserialize)]
struct Several {
    company_id: String,
    assets: Vec<Asset>,
    method: String,
    period_start: String,
    period_end: String,
}

/// What each asset takes in its first year, and what they all take in each of the next five.
///
/// An asset whose life has ended takes nothing.
pub fn depreciation_batch_from_json(payload: &Value) -> Result<Value, String> {
    let sent: Several = read(payload)?;
    let method = Method::named(&sent.method)?;
    let mut by_year = vec![Money::zero(); 5];
    let mut rows = Vec::with_capacity(sent.assets.len());
    for asset in &sent.assets {
        let years = schedule(method, &asset.cost, &asset.salvage, asset.useful_life_years)
            .map_err(|why| format!("{}: {why}", asset.asset_id))?;
        for (all, year) in by_year.iter_mut().zip(&years) {
            *all = all.plus(&year.charge);
        }
        rows.push(json!({
            "asset_id": asset.asset_id,
            "annual_depreciation": text(&years[0].charge, 2),
            "accumulated": text(&years[0].accumulated, 2),
        }));
    }
    let forecast: Vec<Value> = (1..)
        .zip(&by_year)
        .map(|(year, charge): (i64, &Money)| json!({"year": year, "depreciation": text(charge, 2)}))
        .collect();
    Ok(json!({
        "company_id": sent.company_id,
        "period": {"start": sent.period_start, "end": sent.period_end},
        "total_depreciation": text(&by_year[0], 2),
        "asset_depreciation": rows,
        "schedule": forecast,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct One {
    cost: Money,
    salvage_value: Money,
    useful_life: i64,
    method: String,
}

/// One asset, year by year. The yearly and the monthly amount are those of the first year.
pub fn depreciation_method_from_json(payload: &Value) -> Result<Value, String> {
    let sent: One = read(payload)?;
    let method = Method::named(&sent.method)?;
    let years = schedule(method, &sent.cost, &sent.salvage_value, sent.useful_life)?;
    let first = &yearly(method, &sent.cost, &sent.salvage_value, sent.useful_life)?[0];
    Ok(json!({
        "method": sent.method,
        "annual_depreciation": text(first, 2),
        "monthly_depreciation": text(&first.over(&Money::from_i64(12)), 2),
        "depreciation_schedule": lines(&years),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Quick {
    cost: Money,
    #[serde(default)]
    salvage_value: Money,
    useful_life: i64,
    #[serde(default)]
    method: String,
}

/// The short question of the live calculator. No method is straight line, and a name that is not a method is refused.
pub fn quick_depreciation(payload: &Value) -> Result<Value, StoreError> {
    let sent: Quick = read(payload).map_err(StoreError::Invalid)?;
    let name = if sent.method.is_empty() {
        "straight_line"
    } else {
        &sent.method
    };
    let years = Method::named(name)
        .and_then(|method| schedule(method, &sent.cost, &sent.salvage_value, sent.useful_life))
        .map_err(StoreError::Invalid)?;
    Ok(json!({
        "method": name,
        "total_depreciable": text(&sent.cost.minus(&sent.salvage_value), 2),
        "schedule": lines(&years),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quick(method: &str, cost: i64, salvage: i64, life: i64) -> Result<Value, StoreError> {
        quick_depreciation(&json!({
            "cost": cost, "salvage_value": salvage, "useful_life": life, "method": method
        }))
    }

    fn column(answer: &Value, name: &str) -> Vec<String> {
        let rows = answer["schedule"].as_array().expect("a schedule");
        rows.iter()
            .map(|row| row[name].as_str().expect("an amount").to_string())
            .collect()
    }

    fn several(method: &str, assets: Value) -> Result<Value, String> {
        depreciation_batch_from_json(&json!({
            "company_id": "c", "method": method, "period_start": "2026-01-01", "period_end": "2026-12-31", "assets": assets
        }))
    }

    #[test]
    fn straight_line_ends_at_what_the_asset_will_be_sold_for() {
        let answer = quick("", 1000, 100, 3).unwrap();
        assert_eq!(answer["method"], json!("straight_line"));
        assert_eq!(answer["total_depreciable"], json!("900.00"));
        assert_eq!(
            column(&answer, "book_value"),
            ["700.00", "400.00", "100.00"]
        );
    }

    #[test]
    fn the_lines_add_up_to_the_cent() {
        let answer = quick("straight_line", 100, 0, 3).unwrap();
        assert_eq!(column(&answer, "depreciation"), ["33.33", "33.34", "33.33"]);
        assert_eq!(column(&answer, "accumulated"), ["33.33", "66.67", "100.00"]);
    }

    #[test]
    fn a_declining_charge_gets_smaller_every_year() {
        let answer = quick("declining_balance", 1000, 0, 5).unwrap();
        assert_eq!(
            column(&answer, "depreciation"),
            ["400.00", "240.00", "144.00", "86.40", "51.84"]
        );
        assert_eq!(column(&answer, "book_value")[4], "77.76");
    }

    #[test]
    fn a_declining_charge_stops_at_what_the_asset_will_be_sold_for() {
        let answer = quick("double_declining", 10_000, 1_000, 5).unwrap();
        assert_eq!(
            column(&answer, "depreciation"),
            ["4000.00", "2400.00", "1440.00", "864.00", "296.00"]
        );
        assert_eq!(column(&answer, "book_value")[4], "1000.00");
        // a life of one year would take twice the cost
        assert_eq!(
            column(
                &quick("double_declining", 100, 10, 1).unwrap(),
                "depreciation"
            ),
            ["90.00"]
        );
    }

    #[test]
    fn the_sum_of_the_years_takes_the_most_first() {
        let answer = quick("sum_of_years", 1000, 0, 4).unwrap();
        assert_eq!(
            column(&answer, "depreciation"),
            ["400.00", "300.00", "200.00", "100.00"]
        );
    }

    #[test]
    fn a_name_that_is_not_a_method_is_refused() {
        assert!(matches!(
            quick("sum of years", 1000, 0, 4),
            Err(StoreError::Invalid(_))
        ));
        assert!(several("units", json!([])).is_err());
    }

    #[test]
    fn a_life_or_an_amount_that_cannot_be_is_refused() {
        assert!(quick("straight_line", 1000, 0, 0).is_err());
        assert!(quick("straight_line", 1000, 0, 100_000).is_err());
        assert!(quick("straight_line", 1000, 1001, 5).is_err());
        assert!(quick("straight_line", -1, 0, 5).is_err());
        let why = several("straight_line", json!([{"asset_id": "van", "cost": 1}])).unwrap_err();
        assert!(why.contains("useful_life_years"), "{why}");
    }

    #[test]
    fn one_asset_says_what_its_first_year_takes() {
        let answer = depreciation_method_from_json(&json!({
            "method": "double_declining", "cost": 10000, "salvage_value": 1000, "useful_life": 5
        }))
        .unwrap();
        assert_eq!(answer["annual_depreciation"], json!("4000.00"));
        assert_eq!(answer["monthly_depreciation"], json!("333.33"));
        assert_eq!(
            answer["depreciation_schedule"][1]["depreciation"],
            json!("2400.00")
        );
    }

    #[test]
    fn an_asset_whose_life_has_ended_takes_nothing() {
        let answer = several(
            "straight_line",
            json!([
                {"asset_id": "a", "cost": 1200, "useful_life_years": 4},
                {"asset_id": "b", "cost": 600, "useful_life_years": 2}
            ]),
        )
        .unwrap();
        assert_eq!(answer["total_depreciation"], json!("600.00"));
        assert_eq!(
            column(&answer, "depreciation"),
            ["600.00", "600.00", "300.00", "300.00", "0.00"]
        );
    }

    #[test]
    fn several_assets_never_take_more_than_they_cost() {
        let answer = several(
            "declining_balance",
            json!([{"asset_id": "a", "cost": 2000, "useful_life_years": 5}]),
        )
        .unwrap();
        assert_eq!(
            column(&answer, "depreciation"),
            ["800.00", "480.00", "288.00", "172.80", "103.68"]
        );
    }

    #[test]
    fn a_long_amount_keeps_every_digit() {
        let answer = depreciation_method_from_json(&json!({
            "method": "straight_line", "cost": "200000000000000000000.02", "salvage_value": 0, "useful_life": 2
        }))
        .unwrap();
        assert_eq!(
            answer["annual_depreciation"],
            json!("100000000000000000000.01")
        );
    }
}
