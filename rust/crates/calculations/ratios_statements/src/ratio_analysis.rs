//! What a balance sheet and an income statement say about a company, how it stands beside others, and where it is going.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{as_sent, hundredths, read, text, Lines};
use vimbai_common::Money;

use crate::{days, days_in_year, mean, minus, moved, over, plus, share, shown};

#[derive(Debug, Clone, Deserialize)]
struct RatiosRequest {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    period: Value,
    #[serde(default)]
    balance_sheet: Map<String, Value>,
    #[serde(default)]
    income_statement: Map<String, Value>,
    #[serde(default)]
    days_in_year: Option<Money>,
}

/// The ratios, with a score made of four of them.
///
/// - a line that was not sent is in `missing_figures`, and every ratio that needs it is null;
/// - nothing is divided by zero or by less: without interest there is no cover of it, without a profit no price for it, and
///   without equity no return on it;
/// - the market value is the one the caller sends. It is never made from the equity.
///
/// The score is the mean of half the current ratio, the net margin and fifty, a hundred less twenty times the debt to equity,
/// and fifty times the asset turnover, each no more than a hundred. It is something to look at, not a rating.
///
/// Until 2026-12-26 a company without a market value was worth three times its equity, one without interest paid one dollar of
/// it, and profit before interest was the net profit when it was not sent.
pub fn ratios_from_json(payload: &Value) -> Result<Value, String> {
    let request: RatiosRequest = read(payload)?;
    let year = days_in_year(request.days_in_year)?;
    let mut sheet = Lines::of(&request.balance_sheet);
    let current = sheet.need("current_assets")?;
    let soon = sheet.need("current_liabilities")?;
    let assets = sheet.need("total_assets")?;
    let debt = sheet.need("total_debt")?;
    let equity = sheet.need("total_equity")?;
    let stock = sheet.need("inventory")?;
    let owed_to_us = sheet.need("accounts_receivable")?;
    let owed_by_us = sheet.need("accounts_payable")?;
    let cash = plus(
        sheet.need("cash")?.as_ref(),
        sheet.need("marketable_securities")?.as_ref(),
    );
    let market = sheet.need("market_cap")?;
    let mut income = Lines::of(&request.income_statement);
    let revenue = income.need("revenue")?;
    let profit = income.need("net_income")?;
    let before_interest = income.need("ebit")?;
    let cogs = income.need("cogs")?;
    let interest = income.need("interest_expense")?;
    let mut missing = sheet.missing;
    missing.extend(income.missing);

    let [current, soon, assets, debt, equity, stock, cash, market] = [
        &current, &soon, &assets, &debt, &equity, &stock, &cash, &market,
    ]
    .map(Option::as_ref);
    let [revenue, profit, before_interest, cogs] =
        [&revenue, &profit, &before_interest, &cogs].map(Option::as_ref);
    let owed_to_us = owed_to_us.as_ref();

    let liquid = over(current, soon);
    let net_margin = share(profit, revenue);
    let geared = over(debt, equity);
    let turned = over(revenue, assets);

    let hundred = Money::from_i64(100);
    let capped = |part: Money| part.min(hundred.clone());
    let score = mean([
        liquid.as_ref().map(|r| capped(r.times(&hundredths(50)))),
        net_margin
            .as_ref()
            .map(|r| capped(r.plus(&Money::from_i64(50)))),
        geared
            .as_ref()
            .map(|r| capped(hundred.minus(&r.times(&Money::from_i64(20))))),
        turned
            .as_ref()
            .map(|r| capped(r.times(&Money::from_i64(50)))),
    ]);

    let mut recommendations = Vec::new();
    if liquid.as_ref().is_some_and(|r| *r < hundredths(150)) {
        recommendations.push("Improve liquidity position");
    }
    if net_margin
        .as_ref()
        .is_some_and(|r| *r < Money::from_i64(10))
    {
        recommendations.push("Focus on cost reduction");
    }
    if geared.as_ref().is_some_and(|r| *r > Money::from_i64(2)) {
        recommendations.push("Consider debt reduction");
    }

    Ok(json!({
        "company_id": request.company_id,
        "period": request.period,
        "liquidity_ratios": {
            "current_ratio": shown(liquid, 4),
            "quick_ratio": shown(over(minus(current, stock).as_ref(), soon), 4),
            "cash_ratio": shown(over(cash, soon), 4),
            "working_capital": minus(current, soon).as_ref().map(as_sent),
        },
        "profitability_ratios": {
            "gross_margin": shown(share(minus(revenue, cogs).as_ref(), revenue), 2),
            "operating_margin": shown(share(before_interest, revenue), 2),
            "net_margin": shown(net_margin, 2),
            "roe": shown(share(profit, equity), 2),
            "roa": shown(share(profit, assets), 2),
            "roce": shown(share(before_interest, minus(assets, soon).as_ref()), 2),
        },
        "leverage_ratios": {
            "debt_to_equity": shown(geared, 4),
            "debt_to_assets": shown(over(debt, assets), 4),
            "interest_coverage": shown(over(before_interest, interest.as_ref()), 2),
            "equity_multiplier": shown(over(assets, equity), 4),
        },
        "efficiency_ratios": {
            "asset_turnover": shown(turned, 4),
            "inventory_turnover": shown(over(cogs, stock), 4),
            "ar_turnover": shown(over(revenue, owed_to_us), 4),
            "ap_turnover": shown(over(cogs, owed_by_us.as_ref()), 4),
            "days_sales_outstanding": shown(days(owed_to_us, revenue, &year), 2),
        },
        "valuation_ratios": {
            "pe_ratio": shown(over(market, profit), 2),
            "pb_ratio": shown(over(market, equity), 2),
            "ps_ratio": shown(over(market, revenue), 2),
        },
        "overall_score": shown(score, 2),
        "missing_figures": missing,
        "recommendations": recommendations,
    }))
}

/// The ratios that are better when they are smaller. A caller can name more of them in `lower_is_better`.
const SMALLER_IS_BETTER: [&str; 7] = [
    "debt_to_equity",
    "debt_to_assets",
    "debt_ratio",
    "equity_multiplier",
    "days_sales_outstanding",
    "days_inventory_outstanding",
    "cash_conversion_cycle",
];

fn smaller_is_better(ratio: &str, named: &[String]) -> bool {
    SMALLER_IS_BETTER.contains(&ratio) || named.iter().any(|name| name == ratio)
}

#[derive(Debug, Clone, Deserialize)]
struct PeersRequest {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    industry: Value,
    company_ratios: Map<String, Value>,
    #[serde(default)]
    peer_ratios: Vec<Map<String, Value>>,
    #[serde(default)]
    lower_is_better: Vec<String>,
}

/// Where the company stands among others.
///
/// The percentile is the part of them all, itself included, whose figure is below its own, so it never reaches 100, and one that
/// only equals the best is not above it. A company that does better than 70% of them is strong there, and below 30% it is weak;
/// for a debt or a number of days, better is lower. One that did not send a figure is left out of that comparison, and with
/// nobody to compare with the place is null.
///
/// Until 2026-12-26 a figure nobody had sent counted as zero, the company with the most debt was the strongest, and the average
/// of the industry was always 50.
pub fn peer_comparison_from_json(payload: &Value) -> Result<Value, String> {
    let request: PeersRequest = read(payload)?;
    let own = Lines::of(&request.company_ratios);
    let mut rankings = Map::new();
    let (mut strengths, mut weaknesses, mut improvement) = (Vec::new(), Vec::new(), Vec::new());
    for name in request.company_ratios.keys() {
        let mut others = Vec::new();
        for peer in &request.peer_ratios {
            others.extend(Lines::of(peer).read(name)?);
        }
        let value = own.read(name)?.filter(|_| !others.is_empty());
        let Some(value) = value else {
            rankings.insert(name.clone(), Value::Null);
            continue;
        };
        let all = Money::from_u64(others.len() as u64 + 1);
        let place = |count: usize| {
            Money::from_u64(count as u64)
                .times(&Money::from_i64(100))
                .over(&all)
        };
        let below = place(others.iter().filter(|other| **other < value).count());
        let better = if smaller_is_better(name, &request.lower_is_better) {
            place(others.iter().filter(|other| **other > value).count())
        } else {
            below.clone()
        };
        rankings.insert(name.clone(), text(&below, 2));
        if better >= Money::from_i64(70) {
            strengths.push(name);
        }
        if better < Money::from_i64(30) {
            weaknesses.push(name);
            let average = mean(others.into_iter().map(Some));
            improvement.push(json!({ "ratio": name, "industry_avg": shown(average, 4) }));
        }
    }
    Ok(json!({
        "company_id": request.company_id,
        "industry": request.industry,
        "percentile_rankings": rankings,
        "strengths": strengths,
        "weaknesses": weaknesses,
        "improvement_areas": improvement,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct TrendRequest {
    #[serde(default)]
    company_id: Value,
    #[serde(default)]
    ratio_history: Map<String, Value>,
    #[serde(default)]
    lower_is_better: Vec<String>,
}

/// How each ratio moved from its first figure to its last, and where it would be after one more step of the same size.
///
/// A series needs two figures for that; one alone is `stable` and has no forecast. A period without a figure is null and is
/// passed over. A debt or a number of days improves when it falls.
///
/// Until 2026-12-26 the forecast was the last figure and 2%, so a falling margin was always said to rise, and a ratio that did
/// not move was declining.
pub fn trend_from_json(payload: &Value) -> Result<Value, String> {
    let request: TrendRequest = read(payload)?;
    let (mut summary, mut momentum, mut predictions) = (Map::new(), Map::new(), Map::new());
    for (name, series) in &request.ratio_history {
        let sent: Vec<Option<Money>> =
            read(series).map_err(|why| format!("ratio_history.{name}: {why}"))?;
        let figures: Vec<Money> = sent.into_iter().flatten().collect();
        let (first, last) = match figures.as_slice() {
            [first, .., last] => (first, last),
            few => {
                summary.insert(name.clone(), json!({ "current": few.first().map(as_sent) }));
                momentum.insert(name.clone(), json!("stable"));
                continue;
            }
        };
        let change = last.minus(first);
        let steps = Money::from_u64(figures.len() as u64 - 1);
        let next = last.plus(&change.over(&steps));
        let direction = if change.is_zero() {
            "stable"
        } else if change.is_negative() == smaller_is_better(name, &request.lower_is_better) {
            "improving"
        } else {
            "declining"
        };
        summary.insert(
            name.clone(),
            json!({
                "change": text(&change, 4),
                "pct_change": shown(moved(last, first), 2),
                "current": as_sent(last),
                "average": shown(mean(figures.iter().cloned().map(Some)), 4),
            }),
        );
        momentum.insert(name.clone(), json!(direction));
        predictions.insert(name.clone(), text(&next, 4));
    }
    Ok(json!({
        "company_id": request.company_id,
        "trend_summary": summary,
        "momentum": momentum,
        "predictions": predictions,
        "alerts": [],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company() -> Value {
        json!({
            "company_id": "c-1", "period": "FY2026",
            "balance_sheet": {
                "current_assets": 3_000_000, "current_liabilities": 2_000_000, "total_assets": 9_000_000,
                "total_debt": 5_000_000, "total_equity": 4_000_000, "inventory": 600_000,
                "accounts_receivable": 1_100_000, "accounts_payable": 450_000, "cash": 500_000,
                "marketable_securities": 250_000, "market_cap": 14_000_000
            },
            "income_statement": {
                "revenue": 10_000_000, "net_income": 800_000, "ebit": 1_200_000, "cogs": 6_000_000,
                "interest_expense": 300_000
            }
        })
    }

    #[test]
    fn every_ratio_of_a_whole_company() {
        let out = ratios_from_json(&company()).unwrap();
        assert_eq!(
            out["liquidity_ratios"],
            json!({ "current_ratio": "1.5000", "quick_ratio": "1.2000", "cash_ratio": "0.3750",
                    "working_capital": "1000000.00" })
        );
        assert_eq!(
            out["profitability_ratios"],
            json!({ "gross_margin": "40.00", "operating_margin": "12.00", "net_margin": "8.00",
                    "roe": "20.00", "roa": "8.89", "roce": "17.14" })
        );
        assert_eq!(
            out["leverage_ratios"],
            json!({ "debt_to_equity": "1.2500", "debt_to_assets": "0.5556", "interest_coverage": "4.00",
                    "equity_multiplier": "2.2500" })
        );
        assert_eq!(
            out["efficiency_ratios"],
            json!({ "asset_turnover": "1.1111", "inventory_turnover": "10.0000", "ar_turnover": "9.0909",
                    "ap_turnover": "13.3333", "days_sales_outstanding": "40.15" })
        );
        assert_eq!(
            out["valuation_ratios"],
            json!({ "pe_ratio": "17.50", "pb_ratio": "3.50", "ps_ratio": "1.40" })
        );
        // 0.75, 58, 75 and 55.5556, over four
        assert_eq!(out["overall_score"], "47.33");
        assert_eq!(out["recommendations"], json!(["Focus on cost reduction"]));
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn nothing_stands_in_for_a_market_value_or_a_profit_that_was_not_sent() {
        let mut asked = company();
        asked["balance_sheet"]["market_cap"] = Value::Null;
        asked["income_statement"]["ebit"] = Value::Null;
        let out = ratios_from_json(&asked).unwrap();
        assert_eq!(out["missing_figures"], json!(["market_cap", "ebit"]));
        assert_eq!(
            out["valuation_ratios"],
            json!({ "pe_ratio": null, "pb_ratio": null, "ps_ratio": null })
        );
        assert!(out["profitability_ratios"]["operating_margin"].is_null());
        assert!(out["leverage_ratios"]["interest_coverage"].is_null());
        assert_eq!(out["profitability_ratios"]["net_margin"], "8.00");
    }

    #[test]
    fn a_company_without_interest_profit_or_equity_has_no_ratio_to_them() {
        let mut asked = company();
        asked["income_statement"]["interest_expense"] = json!(0);
        asked["income_statement"]["net_income"] = json!(-5);
        asked["balance_sheet"]["total_equity"] = json!(-1);
        let out = ratios_from_json(&asked).unwrap();
        assert!(out["leverage_ratios"]["interest_coverage"].is_null());
        assert!(out["valuation_ratios"]["pe_ratio"].is_null());
        assert!(out["profitability_ratios"]["roe"].is_null());
        assert!(out["overall_score"].is_null());
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn a_long_amount_keeps_its_digits_and_an_unreadable_one_is_refused() {
        let mut asked = company();
        asked["balance_sheet"]["current_assets"] = json!("123456789012345678901234567890.000002");
        asked["balance_sheet"]["current_liabilities"] = json!("0.000001");
        let out = ratios_from_json(&asked).unwrap();
        assert_eq!(
            out["liquidity_ratios"]["working_capital"],
            "123456789012345678901234567890.000001"
        );
        asked["balance_sheet"]["cash"] = json!("plenty");
        assert!(ratios_from_json(&asked).unwrap_err().contains("cash"));
    }

    #[test]
    fn the_limits_are_met_by_the_figure_and_not_by_what_is_shown() {
        let mut asked = company();
        asked["balance_sheet"]["current_assets"] = json!("2999999.99");
        let out = ratios_from_json(&asked).unwrap();
        assert_eq!(out["liquidity_ratios"]["current_ratio"], "1.5000");
        assert_eq!(out["recommendations"][0], "Improve liquidity position");
    }

    #[test]
    fn a_year_can_have_360_days() {
        let asked = json!({
            "balance_sheet": { "accounts_receivable": 100 }, "income_statement": { "revenue": 3600 }, "days_in_year": 360
        });
        let out = ratios_from_json(&asked).unwrap();
        assert_eq!(out["efficiency_ratios"]["days_sales_outstanding"], "10.00");
    }

    #[test]
    fn a_place_among_others() {
        let out = peer_comparison_from_json(&json!({
            "company_id": "c-1", "industry": "Retail",
            "company_ratios": { "current_ratio": 1.5, "debt_to_equity": 1.9, "net_margin": 12, "roe": 5 },
            "peer_ratios": [
                { "current_ratio": 2, "debt_to_equity": 0.8, "net_margin": 12 },
                { "current_ratio": 1.1, "debt_to_equity": 1, "net_margin": 5 },
                { "current_ratio": 1.7, "debt_to_equity": 1.2 }
            ]
        }))
        .unwrap();
        // the most debt of the four is the weakest place, and the peer without a margin is not counted with zero
        assert_eq!(
            out["percentile_rankings"],
            json!({ "current_ratio": "25.00", "debt_to_equity": "75.00", "net_margin": "33.33", "roe": null })
        );
        assert_eq!(
            out["weaknesses"],
            json!(["current_ratio", "debt_to_equity"])
        );
        assert_eq!(out["strengths"], json!([]));
        assert_eq!(
            out["improvement_areas"],
            json!([{ "ratio": "current_ratio", "industry_avg": "1.6000" },
                   { "ratio": "debt_to_equity", "industry_avg": "1.0000" }])
        );
    }

    #[test]
    fn a_trend_goes_on_the_way_it_went() {
        let out = trend_from_json(&json!({
            "ratio_history": {
                "net_margin": [12, 10, 8], "debt_to_equity": [2, null, 1], "roe": [5, 5], "quick_ratio": [0.9],
                "roa": [-4, -2], "roce": []
            }
        }))
        .unwrap();
        assert_eq!(
            out["momentum"],
            json!({ "net_margin": "declining", "debt_to_equity": "improving", "roe": "stable",
                    "quick_ratio": "stable", "roa": "improving", "roce": "stable" })
        );
        assert_eq!(
            out["predictions"],
            json!({ "net_margin": "6.0000", "debt_to_equity": "0.0000", "roe": "5.0000", "roa": "0.0000" })
        );
        assert_eq!(
            out["trend_summary"]["net_margin"],
            json!({ "change": "-4.0000", "pct_change": "-33.33", "current": "8.00", "average": "10.0000" })
        );
        assert_eq!(out["trend_summary"]["roa"]["pct_change"], "50.00");
        assert_eq!(
            out["trend_summary"]["quick_ratio"],
            json!({ "current": "0.90" })
        );
        assert_eq!(out["trend_summary"]["roce"], json!({ "current": null }));
        assert!(trend_from_json(&json!({ "ratio_history": { "roe": ["high"] } })).is_err());
    }
}
