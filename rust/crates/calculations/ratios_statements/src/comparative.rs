//! Periods beside each other: what changed, how each line grew, and how far the result was from the budget.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use vimbai_common::figures::{as_sent, read, Lines};
use vimbai_common::Money;
use vimbai_market_risk::growth;

use crate::{mean, minus, moved, share, shown};

/// A line by its field and its title, and the two others it is the difference of when it was not sent.
type Line = (&'static str, &'static str, Option<(usize, usize)>);

/// The lines that are compared.
const LINES: [Line; 10] = [
    ("revenue", "Revenue", None),
    ("cost_of_sales", "Cost of Sales", None),
    ("gross_profit", "Gross Profit", Some((REVENUE, 1))),
    ("operating_expenses", "Operating Expenses", None),
    (
        "operating_profit",
        "Operating Profit",
        Some((GROSS_PROFIT, 3)),
    ),
    ("net_profit", "Net Profit", None),
    ("total_assets", "Total Assets", None),
    ("total_liabilities", "Total Liabilities", None),
    ("total_equity", "Total Equity", Some((ASSETS, LIABILITIES))),
    ("cash_from_operations", "Cash from Operations", None),
];
const REVENUE: usize = 0;
const GROSS_PROFIT: usize = 2;
const OPERATING_PROFIT: usize = 4;
const NET_PROFIT: usize = 5;
const ASSETS: usize = 6;
const LIABILITIES: usize = 7;
const EQUITY: usize = 8;

/// The places that growth over years is worked out to.
const PLACES: u16 = 20;

struct Period {
    name: String,
    lines: Vec<Option<Money>>,
}

impl Period {
    fn line(&self, line: usize) -> Option<&Money> {
        self.lines[line].as_ref()
    }
}

/// How much a line grew each step, in hundredths, had it grown by the same part every time.
fn each_step(
    first: Option<&Money>,
    last: Option<&Money>,
    steps: usize,
) -> Result<Option<Money>, String> {
    let zero = Money::zero();
    let (Some(first), Some(last)) = (first, last) else {
        return Ok(None);
    };
    if steps == 0 || *first <= zero || *last <= zero {
        return Ok(None);
    }
    let power = growth::logarithm(&last.over(first), PLACES)?.over(&Money::from_u64(steps as u64));
    let grown = growth::e_to(&power, PLACES)?.minus(&Money::from_i64(1));
    Ok(Some(grown.times(&Money::from_i64(100))))
}

fn change(now: Option<&Money>, before: Option<&Money>) -> Option<Money> {
    now.zip(before).and_then(|(now, before)| moved(now, before))
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: Value,
    periods: Vec<Map<String, Value>>,
    #[serde(default = "yes")]
    include_trend: bool,
    #[serde(default = "yes")]
    include_ratio_comparison: bool,
    #[serde(default)]
    industry_benchmarks: Map<String, Value>,
}

/// The periods of a company, the oldest first, each with a name of its own.
///
/// - the last two are compared line by line, and four of the lines are followed from the first to the last;
/// - the gross and the operating profit and the equity are worked out when they are not sent. Any other line that is not there
///   is in `missing_figures`, and what needs it is null;
/// - from nothing there is no percentage. The change itself is still there;
/// - the ratios have a benchmark beside them when the caller sends one in `industry_benchmarks`.
///
/// Until 2026-12-26 no figures were asked for: every company had a revenue of 10,000,000 that grew by a twentieth. Those are now
/// at `example_from_json`, which says that they are made up.
pub fn analyze_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let mut missing = Vec::new();
    let mut names = BTreeSet::new();
    let mut periods = Vec::with_capacity(request.periods.len());
    for sent in &request.periods {
        let name = match sent.get("period") {
            Some(Value::String(name)) if !name.is_empty() => name.clone(),
            _ => return Err("every period needs its name in period".to_string()),
        };
        if !names.insert(name.clone()) {
            return Err(format!("{name} was sent twice"));
        }
        let sheet = Lines::of(sent);
        let mut lines: Vec<Option<Money>> = Vec::with_capacity(LINES.len());
        for (field, _, difference) in LINES {
            let line = sheet.read(field).map_err(|why| format!("{name}: {why}"))?;
            let line = line.or_else(|| {
                difference.and_then(|(whole, part)| {
                    minus(lines.get(whole)?.as_ref(), lines.get(part)?.as_ref())
                })
            });
            if line.is_none() {
                missing.push(format!("{name}: {field}"));
            }
            lines.push(line);
        }
        periods.push(Period { name, lines });
    }
    let (Some(first), Some(last)) = (periods.first(), periods.last()) else {
        return Err("periods is needed, with at least one".to_string());
    };
    let before = periods.len().checked_sub(2).map(|index| &periods[index]);
    let steps = periods.len() - 1;

    let trend = if request.include_trend {
        let mut items = Vec::new();
        for line in [REVENUE, NET_PROFIT, ASSETS, OPERATING_PROFIT] {
            let base = first.line(line);
            items.push(json!({
                "item_name": LINES[line].1,
                "base_period_value": base.map(as_sent),
                "periods": periods.iter().map(|period| json!({
                    "period": period.name,
                    "value": period.line(line).map(as_sent),
                })).collect::<Vec<_>>(),
                "trend_percentages": periods.iter()
                    .map(|period| shown(share(period.line(line), base), 2)).collect::<Vec<_>>(),
                "compound_annual_growth_rate": shown(each_step(base, last.line(line), steps)?, 2),
            }));
        }
        Some(items)
    } else {
        None
    };

    let benchmarks = Lines::of(&request.industry_benchmarks);
    let ratios = match before.filter(|_| request.include_ratio_comparison) {
        Some(before) => {
            let mut ratios = Vec::new();
            for (field, title, part, whole) in [
                ("gross_margin", "Gross Margin", GROSS_PROFIT, REVENUE),
                (
                    "operating_margin",
                    "Operating Margin",
                    OPERATING_PROFIT,
                    REVENUE,
                ),
                ("return_on_assets", "Return on Assets", NET_PROFIT, ASSETS),
                ("debt_ratio", "Debt Ratio", LIABILITIES, ASSETS),
            ] {
                let of = |period: &Period| share(period.line(part), period.line(whole));
                let (now, then) = (of(last), of(before));
                ratios.push(json!({
                    "ratio_name": title,
                    "change": shown(minus(now.as_ref(), then.as_ref()), 2),
                    "current_value": shown(now, 2),
                    "prior_value": shown(then, 2),
                    "industry_benchmark": benchmarks.read(field)?.as_ref().map(as_sent),
                }));
            }
            Some(ratios)
        }
        None => None,
    };

    let horizontal: Vec<Value> = before
        .into_iter()
        .flat_map(|before| {
            LINES.iter().enumerate().map(|(line, (_, title, _))| {
                let (now, then) = (last.line(line), before.line(line));
                let apart = minus(now, then);
                json!({
                    "item_name": title,
                    "current_period": now.map(as_sent),
                    "prior_period": then.map(as_sent),
                    "change": apart.as_ref().map(as_sent),
                    "absolute_change": apart.as_ref().map(|apart| as_sent(&apart.abs())),
                    "change_percentage": shown(change(now, then), 2),
                })
            })
        })
        .collect();
    let grown = periods
        .windows(2)
        .map(|pair| change(pair[1].line(REVENUE), pair[0].line(REVENUE)));
    let margins = periods
        .iter()
        .map(|period| share(period.line(NET_PROFIT), period.line(REVENUE)));
    Ok(json!({
        "company_id": request.company_id,
        "periods": periods.iter().map(|period| &period.name).collect::<Vec<_>>(),
        "horizontal_analysis": horizontal,
        "trend_analysis": trend,
        "ratio_comparison": ratios,
        "summary_statistics": {
            "average_revenue_growth": shown(mean(grown), 2),
            "average_profit_margin": shown(mean(margins), 2),
            "total_asset_growth": shown(before.and_then(|_| change(last.line(ASSETS), first.line(ASSETS))), 2),
            "equity_compound_growth": shown(each_step(first.line(EQUITY), last.line(EQUITY), steps)?, 2),
        },
        "missing_figures": missing,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct ExampleRequest {
    #[serde(default = "five")]
    number_of_periods: u32,
}

fn five() -> u32 {
    5
}

/// Made-up periods to try `analyze_from_json` with, one to ten of them. They are nobody's figures and the answer says so.
pub fn example_from_json(payload: &Value) -> Result<Value, String> {
    let request: ExampleRequest = read(payload)?;
    let periods: Vec<Value> = (0..request.number_of_periods.clamp(1, 10))
        .map(|step| {
            // 10,000,000, and a twentieth of that more every time; the rest is in hundredths of it
            let hundredth = Money::from_u64(100_000 + 5_000 * u64::from(step));
            let part = |of: i64| as_sent(&hundredth.times(&Money::from_i64(of)));
            json!({
                "period": format!("Period {}", step + 1),
                "revenue": part(100),
                "cost_of_sales": part(55),
                "operating_expenses": part(20),
                "net_profit": part(18),
                "total_assets": part(400),
                "total_liabilities": part(220),
                "cash_from_operations": part(22),
            })
        })
        .collect();
    Ok(json!({ "synthetic": true, "periods": periods }))
}

#[derive(Debug, Clone, Deserialize)]
struct ItemRequest {
    current_value: Money,
    prior_value: Money,
    #[serde(default)]
    item_name: String,
    #[serde(default)]
    is_cost: bool,
}

/// One line now and before. More is favorable, and for a cost less is: the caller says so with `is_cost`.
pub fn horizontal_from_json(payload: &Value) -> Result<Value, String> {
    let request: ItemRequest = read(payload)?;
    let (now, before) = (&request.current_value, &request.prior_value);
    let apart = now.minus(before);
    let verdict = if apart.is_zero() {
        "No change"
    } else if apart.is_negative() == request.is_cost {
        "Favorable"
    } else {
        "Unfavorable"
    };
    Ok(json!({
        "item_name": request.item_name,
        "current_period": as_sent(now),
        "prior_period": as_sent(before),
        "absolute_change": as_sent(&apart),
        "percentage_change": shown(moved(now, before), 2),
        "interpretation": verdict,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct SeriesRequest {
    values: Vec<Money>,
    periods: Vec<String>,
}

/// Any figures over time, each as a part of the first. There have to be two at least, and as many names as figures.
pub fn trend_from_json(payload: &Value) -> Result<Value, String> {
    let request: SeriesRequest = read(payload)?;
    if request.values.len() != request.periods.len() {
        return Err("values and periods have to be as many".to_string());
    }
    let ([first, .., last], [from, .., until]) =
        (request.values.as_slice(), request.periods.as_slice())
    else {
        return Err("at least two periods are needed".to_string());
    };
    let grown = request
        .values
        .windows(2)
        .map(|pair| moved(&pair[1], &pair[0]));
    let steps = request.values.len() - 1;
    Ok(json!({
        "base_period": from,
        "base_value": as_sent(first),
        "final_period": until,
        "final_value": as_sent(last),
        "trend_percentages": request.periods.iter().zip(&request.values).map(|(period, value)| json!({
            "period": period,
            "value": as_sent(value),
            "trend": shown(share(Some(value), Some(first)), 2),
        })).collect::<Vec<_>>(),
        "compound_annual_growth_rate": shown(each_step(Some(first), Some(last), steps)?, 2),
        "average_growth": shown(mean(grown), 2),
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct VarianceRequest {
    items: Vec<String>,
    budgeted: Vec<Money>,
    actual: Vec<Money>,
    #[serde(default)]
    cost_items: Vec<String>,
}

/// The result beside the budget. More than planned is favorable, and for the lines named in `cost_items` less is. A line that
/// came out as planned is neither, and adds nothing to either sum.
pub fn variance_from_json(payload: &Value) -> Result<Value, String> {
    let request: VarianceRequest = read(payload)?;
    let count = request.items.len();
    if request.budgeted.len() != count || request.actual.len() != count {
        return Err("items, budgeted and actual have to be as many".to_string());
    }
    let (mut good, mut bad) = (Money::zero(), Money::zero());
    let mut lines = Vec::with_capacity(count);
    for ((item, budgeted), actual) in request
        .items
        .iter()
        .zip(&request.budgeted)
        .zip(&request.actual)
    {
        let apart = actual.minus(budgeted);
        let favorable =
            !apart.is_zero() && apart.is_negative() == request.cost_items.contains(item);
        let side = if favorable { &mut good } else { &mut bad };
        *side = side.plus(&apart.abs());
        lines.push(json!({
            "item": item,
            "budgeted": as_sent(budgeted),
            "actual": as_sent(actual),
            "variance": as_sent(&apart),
            "variance_percentage": shown(moved(actual, budgeted), 2),
            "favorable": favorable,
        }));
    }
    Ok(json!({
        "variances": lines,
        "total_favorable_variance": as_sent(&good),
        "total_unfavorable_variance": as_sent(&bad),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three years: revenue 100, 110 and 121.
    fn years() -> Value {
        let year = |name: &str, revenue: i64, assets: i64| {
            json!({ "period": name, "revenue": revenue, "cost_of_sales": 60, "operating_expenses": 20, "net_profit": 10,
                    "total_assets": assets, "total_liabilities": 150, "cash_from_operations": 0 })
        };
        json!({
            "company_id": "c1",
            "periods": [year("2024", 100, 200), year("2025", 110, 250), year("2026", 121, 300)],
            "industry_benchmarks": { "gross_margin": 45 }
        })
    }

    #[test]
    fn the_periods_are_those_the_company_sent() {
        let out = analyze_from_json(&years()).unwrap();
        assert_eq!(out["periods"], json!(["2024", "2025", "2026"]));
        let lines = out["horizontal_analysis"].as_array().unwrap();
        assert_eq!(lines.len(), 10);
        assert_eq!(
            lines[0],
            json!({ "item_name": "Revenue", "current_period": "121.00", "prior_period": "110.00", "change": "11.00",
                    "absolute_change": "11.00", "change_percentage": "10.00" })
        );
        // worked out: 121 less 60 less 20
        assert_eq!(lines[4]["current_period"], "41.00");
        // from nothing there is a change and no percentage
        assert_eq!(lines[9]["change"], "0.00");
        assert!(lines[9]["change_percentage"].is_null());
        assert_eq!(
            out["trend_analysis"][0]["trend_percentages"],
            json!(["100.00", "110.00", "121.00"])
        );
        assert_eq!(
            out["trend_analysis"][0]["compound_annual_growth_rate"],
            "10.00"
        );
        assert_eq!(out["ratio_comparison"][0]["industry_benchmark"], "45.00");
        assert_eq!(out["ratio_comparison"][3]["current_value"], "50.00");
        assert_eq!(out["ratio_comparison"][3]["change"], "-10.00");
        assert!(out["ratio_comparison"][3]["industry_benchmark"].is_null());
        assert_eq!(
            out["summary_statistics"],
            json!({ "average_revenue_growth": "10.00", "average_profit_margin": "9.12", "total_asset_growth": "50.00",
                    "equity_compound_growth": "73.21" })
        );
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn one_period_is_compared_with_nothing() {
        let mut asked = years();
        asked["periods"] = json!([asked["periods"][0]]);
        let out = analyze_from_json(&asked).unwrap();
        assert_eq!(out["horizontal_analysis"], json!([]));
        assert!(out["ratio_comparison"].is_null());
        assert!(out["summary_statistics"]["average_revenue_growth"].is_null());
        assert!(out["summary_statistics"]["total_asset_growth"].is_null());
        assert!(out["trend_analysis"][0]["compound_annual_growth_rate"].is_null());
        asked["include_trend"] = json!(false);
        assert!(analyze_from_json(&asked).unwrap()["trend_analysis"].is_null());
    }

    #[test]
    fn a_line_that_is_not_there_is_named_and_a_wrong_period_is_refused() {
        let mut asked = years();
        asked["periods"][1]["cost_of_sales"] = Value::Null;
        let out = analyze_from_json(&asked).unwrap();
        assert_eq!(
            out["missing_figures"],
            json!([
                "2025: cost_of_sales",
                "2025: gross_profit",
                "2025: operating_profit"
            ])
        );
        assert!(out["horizontal_analysis"][2]["change"].is_null());
        asked["periods"][1]["period"] = json!("2024");
        assert!(analyze_from_json(&asked).unwrap_err().contains("2024"));
        assert!(analyze_from_json(&json!({ "periods": [] })).is_err());
        assert!(analyze_from_json(&json!({ "periods": [{ "revenue": 1 }] })).is_err());
        assert!(analyze_from_json(&json!({ "company_id": "c1" })).is_err());
    }

    #[test]
    fn the_example_says_that_it_is_made_up() {
        let out = example_from_json(&json!({})).unwrap();
        assert_eq!(out["synthetic"], true);
        assert_eq!(out["periods"][4]["revenue"], "12000000.00");
        let count = |asked: u32| {
            let out = example_from_json(&json!({ "number_of_periods": asked })).unwrap();
            out["periods"].as_array().unwrap().len()
        };
        assert_eq!((count(0), count(11)), (1, 10));
        let read = analyze_from_json(&json!({ "periods": out["periods"] })).unwrap();
        assert_eq!(read["ratio_comparison"][0]["current_value"], "45.00");
        assert_eq!(read["missing_figures"], json!([]));
    }

    #[test]
    fn a_cost_is_better_when_it_is_less() {
        let line = |now: i64, before: i64, is_cost: bool| {
            let asked = json!({ "current_value": now, "prior_value": before, "is_cost": is_cost });
            let out = horizontal_from_json(&asked).unwrap();
            (
                out["interpretation"].clone(),
                out["percentage_change"].clone(),
            )
        };
        assert_eq!(line(500, 400, false), (json!("Favorable"), json!("25.00")));
        assert_eq!(line(500, 400, true), (json!("Unfavorable"), json!("25.00")));
        assert_eq!(line(400, 500, true), (json!("Favorable"), json!("-20.00")));
        assert_eq!(line(400, 500, false).0, "Unfavorable");
        assert_eq!(line(500, 500, true).0, "No change");
        assert!(line(10, 0, false).1.is_null());
    }

    #[test]
    fn figures_over_time() {
        let out = trend_from_json(
            &json!({ "values": [100, 110, 121], "periods": ["2023", "2024", "2025"] }),
        )
        .unwrap();
        assert_eq!(out["trend_percentages"][2]["trend"], "121.00");
        assert_eq!(out["compound_annual_growth_rate"], "10.00");
        assert_eq!(out["average_growth"], "10.00");
        assert_eq!(
            (&out["base_period"], &out["final_period"]),
            (&json!("2023"), &json!("2025"))
        );
        let out =
            trend_from_json(&json!({ "values": [100, 0, 5], "periods": ["a", "b", "c"] })).unwrap();
        assert!(out["average_growth"].is_null());
        assert!(trend_from_json(&json!({ "values": [100], "periods": ["a"] })).is_err());
        assert!(trend_from_json(&json!({ "values": [100, 1], "periods": ["a"] })).is_err());
    }

    #[test]
    fn the_result_beside_the_budget() {
        let out = variance_from_json(&json!({
            "items": ["Sales", "Costs", "Rent", "Wages"], "budgeted": [100, 200, 50, 80], "actual": [120, 180, 50, 90],
            "cost_items": ["Costs", "Rent", "Wages"]
        }))
        .unwrap();
        assert_eq!(out["total_favorable_variance"], "40.00");
        assert_eq!(out["total_unfavorable_variance"], "10.00");
        assert_eq!(out["variances"][1]["variance_percentage"], "-10.00");
        assert_eq!(out["variances"][1]["favorable"], true);
        assert_eq!(out["variances"][2]["favorable"], false);
        assert_eq!(out["variances"][3]["favorable"], false);
        assert!(
            variance_from_json(&json!({ "items": ["A"], "budgeted": [], "actual": [1] })).is_err()
        );
    }
}
