//! What a fund holds, how a set of investments does, and what a change of the interest rate does to a balance sheet.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
struct Holding {
    #[serde(default)]
    holding_id: String,
    #[serde(default)]
    security_name: String,
    shares: Money,
    price: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct FundRequest {
    #[serde(default)]
    fund_id: String,
    #[serde(default)]
    fund_name: String,
    holdings: Vec<Holding>,
    /// What the fund earned in the period, as a part of 1.
    #[serde(default)]
    fund_return: Option<Money>,
    /// What the market it is compared with earned in the same period.
    #[serde(default)]
    benchmark_return: Option<Money>,
    /// How far the two usually are apart.
    #[serde(default)]
    tracking_error: Option<Money>,
}

/// A fund: its worth, its ten largest holdings, and whether it did better than the market.
///
/// `alpha` is what the fund earned above the market, in hundredths, and the information ratio is that over the tracking
/// error. Both need what the fund earned.
///
/// Until 2026-12-26 every fund had earned 8%, its alpha was worked out from 5%, and its tracking error was 2%.
pub fn fund_from_json(payload: &Value) -> Result<Value, String> {
    let request: FundRequest = read(payload)?;
    let mut holdings: Vec<(&Holding, Money)> = Vec::new();
    for holding in &request.holdings {
        if holding.price.is_negative() {
            return Err(format!(
                "holding {}: the price is below zero",
                holding.holding_id
            ));
        }
        holdings.push((holding, holding.shares.times(&holding.price)));
    }
    let worth = Money::sum(holdings.iter().map(|(_, value)| value));
    holdings.sort_by(|a, b| b.1.cmp(&a.1));
    holdings.truncate(10);
    let largest = Money::sum(holdings.iter().map(|(_, value)| value));
    let largest = percent(&largest, &worth);
    let top: Vec<Value> = holdings
        .iter()
        .map(|(holding, value)| {
            json!({
                "holding_id": holding.holding_id,
                "security_name": holding.security_name,
                "value": text(value, 2),
                "weight": text_or_null(percent(value, &worth).as_ref(), 2),
                "shares": holding.shares,
                "price": holding.price,
            })
        })
        .collect();

    let earned = request
        .fund_return
        .as_ref()
        .zip(request.benchmark_return.as_ref());
    let alpha = earned.map(|(fund, market)| fund.minus(market));
    let apart = request.tracking_error.as_ref();
    let information = alpha
        .as_ref()
        .zip(apart)
        .and_then(|(alpha, apart)| ratio(alpha, apart));
    let hundred = Money::from_i64(100);
    let hundredfold = |figure: Option<&Money>| {
        text_or_null(figure.map(|figure| figure.times(&hundred)).as_ref(), 2)
    };

    let mut recommendations = Vec::new();
    if largest
        .as_ref()
        .is_some_and(|part| *part > Money::from_i64(50))
    {
        recommendations.push("High concentration in top 10 holdings - consider diversifying");
    }
    if alpha.as_ref().is_some_and(Money::is_negative) {
        recommendations.push("Negative alpha - review investment strategy");
    }
    if request.holdings.len() < 20 {
        recommendations.push("Low diversification - add more holdings");
    }
    Ok(json!({
        "fund_id": request.fund_id,
        "fund_name": request.fund_name,
        "fund_metrics": {
            "total_nav": text(&worth, 2),
            "holding_count": request.holdings.len(),
            "top10_weight": text_or_null(largest.as_ref(), 2),
        },
        "top_holdings": top,
        "performance_metrics": {
            "fund_return": request.fund_return,
            "benchmark_return": request.benchmark_return,
            "alpha": hundredfold(alpha.as_ref()),
            "tracking_error": hundredfold(apart),
            "information_ratio": text_or_null(information.as_ref(), 4),
        },
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Investment {
    #[serde(default)]
    asset_type: String,
    current_value: Money,
    cost_basis: Money,
    /// As a part of 1, in a year.
    expected_return: Money,
    volatility: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct PortfolioRequest {
    #[serde(default)]
    company_id: String,
    investments: Vec<Investment>,
    risk_free_rate: Money,
    /// How far the investments move together: 1 when they all fall at once, 0 when each goes its own way.
    #[serde(default)]
    correlation: Option<Money>,
}

/// A set of investments: what they gained, how they are spread, and what is earned for the risk.
///
/// One `correlation` stands for every pair. It is 1 when it was not sent, as in the value at risk: the careful side.
///
/// Until 2026-12-26 it was always 0, which shows the lowest risk there can be.
pub fn portfolio_from_json(payload: &Value) -> Result<Value, String> {
    let request: PortfolioRequest = read(payload)?;
    let all = &request.investments;
    let one = Money::from_i64(1);
    let together = request.correlation.clone().unwrap_or_else(|| one.clone());
    if together.is_negative() || together > one {
        return Err("correlation must be from 0 to 1".to_string());
    }
    let value = Money::sum(all.iter().map(|one| &one.current_value));
    let cost = Money::sum(all.iter().map(|one| &one.cost_basis));
    let gain = value.minus(&cost);

    // in the order the kinds were sent
    let mut kinds: Vec<(&str, Money, Money)> = Vec::new();
    for asset in all {
        let (now, paid) = (&asset.current_value, &asset.cost_basis);
        match kinds.iter_mut().find(|kind| kind.0 == asset.asset_type) {
            Some(kind) => (kind.1, kind.2) = (kind.1.plus(now), kind.2.plus(paid)),
            None => kinds.push((&asset.asset_type, now.clone(), paid.clone())),
        }
    }
    let kinds: Vec<Value> = kinds
        .iter()
        .map(|(kind, now, paid)| {
            json!({
                "asset_type": kind,
                "value": text(now, 2),
                "cost": text(paid, 2),
                "allocation_pct": text_or_null(percent(now, &value).as_ref(), 2),
                "gain": text(&now.minus(paid), 2),
            })
        })
        .collect();

    let (mut earns, mut swings, mut squares) = (Money::zero(), Money::zero(), Money::zero());
    for asset in all {
        earns = earns.plus(&asset.current_value.times(&asset.expected_return));
        let swing = asset.current_value.times(&asset.volatility);
        swings = swings.plus(&swing);
        squares = squares.plus(&swing.pow(2));
    }
    let apart = one.minus(&together).times(&squares);
    let swing = apart.plus(&together.times(&swings.pow(2))).square_root();
    let earns = ratio(&earns, &value);
    let swing = swing.and_then(|swing| ratio(&swing, &value));
    let sharpe = earns.as_ref().zip(swing.as_ref());
    let sharpe =
        sharpe.and_then(|(earns, swing)| ratio(&earns.minus(&request.risk_free_rate), swing));
    let hundred = Money::from_i64(100);
    let hundredfold = |figure: Option<&Money>| {
        text_or_null(figure.map(|figure| figure.times(&hundred)).as_ref(), 2)
    };

    let mut recommendations = Vec::new();
    if sharpe
        .as_ref()
        .is_some_and(|sharpe| *sharpe < hundredths(50))
    {
        recommendations.push("Low Sharpe ratio - consider rebalancing portfolio");
    }
    if swing.as_ref().is_some_and(|swing| *swing > hundredths(20)) {
        recommendations.push("High volatility - consider reducing risk");
    }
    if gain.is_negative() {
        recommendations.push("Portfolio in loss - review asset allocation");
    }
    Ok(json!({
        "company_id": request.company_id,
        "portfolio_summary": {
            "total_value": text(&value, 2),
            "total_cost": text(&cost, 2),
            "total_gain": text(&gain, 2),
            "total_return_pct": text_or_null(percent(&gain, &cost).as_ref(), 2),
            "asset_count": all.len(),
        },
        "allocation_analysis": kinds,
        "risk_metrics": {
            "portfolio_return": hundredfold(earns.as_ref()),
            "portfolio_volatility": hundredfold(swing.as_ref()),
            "sharpe_ratio": text_or_null(sharpe.as_ref(), 4),
            "risk_free_rate": hundredfold(Some(&request.risk_free_rate)),
        },
        "recommendations": recommendations,
    }))
}

/// When the rate of an item is set again. The first three are within a year.
const BUCKETS: [&str; 6] = ["0-3m", "3-6m", "6-12m", "1-2y", "2-5y", "5y+"];
const WITHIN_A_YEAR: usize = 3;

#[derive(Debug, Clone, Deserialize)]
struct RateItem {
    #[serde(default)]
    item_id: String,
    balance: Money,
    repricing_bucket: String,
    /// How much of its worth it loses when rates go up by 1, in years.
    #[serde(default)]
    duration: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct RateRequest {
    #[serde(default)]
    company_id: String,
    rate_sensitive_assets: Vec<RateItem>,
    rate_sensitive_liabilities: Vec<RateItem>,
    /// In hundredths: 2 is two percent more.
    current_rate_shock: Money,
}

/// Balance times duration of all the items, or nothing when one of them has no duration.
fn weighted(items: &[RateItem]) -> Option<Money> {
    items.iter().try_fold(Money::zero(), |sum, item| {
        Some(sum.plus(&item.balance.times(item.duration.as_ref()?)))
    })
}

/// What a change of the interest rate does.
///
/// - a gap is what the company lends less what it borrows, among the items whose rate is set again in that time;
/// - `rate_sensitivity_nii` is what the interest of the next year changes by: only the gaps within a year count;
/// - `earnings_at_risk` is the same without its sign, because the rate can go the other way;
/// - `duration_gap` is the duration of the assets less that of the debts, as far as the debts pay for the assets, and
///   `economic_value_change` is what the company is worth less when the rate goes up. Both need a duration for every item;
/// - the rating goes by the change of the interest as a part of the assets: low below 5%, medium below 10%.
///
/// Until 2026-12-26 a rate that is set again after five years counted for next year, the duration gap was always 1.5, half
/// a year stood for the duration of every asset, and a tenth of the debts for the earnings at risk. An item with another
/// time was left out of the gaps without a word.
pub fn rates_from_json(payload: &Value) -> Result<Value, String> {
    let request: RateRequest = read(payload)?;
    let (assets, debts) = (
        &request.rate_sensitive_assets,
        &request.rate_sensitive_liabilities,
    );
    if let Some(odd) = assets
        .iter()
        .chain(debts)
        .find(|item| !BUCKETS.contains(&item.repricing_bucket.as_str()))
    {
        return Err(format!(
            "item {}: repricing_bucket {:?}: use one of {}",
            odd.item_id,
            odd.repricing_bucket,
            BUCKETS.join(", ")
        ));
    }
    let within = |items: &[RateItem], bucket: &str| {
        let items = items.iter().filter(|item| item.repricing_bucket == bucket);
        Money::sum(items.map(|item| &item.balance))
    };
    let mut gaps = Vec::new();
    let (mut so_far, mut a_year) = (Money::zero(), Money::zero());
    for (place, bucket) in BUCKETS.iter().enumerate() {
        let (lent, owed) = (within(assets, bucket), within(debts, bucket));
        let net = lent.minus(&owed);
        so_far = so_far.plus(&net);
        if place < WITHIN_A_YEAR {
            a_year = so_far.clone();
        }
        gaps.push(json!({
            "bucket": bucket,
            "asset_gap": text(&lent, 2),
            "liability_gap": text(&owed, 2),
            "net_gap": text(&net, 2),
            "cumulative_gap": text(&so_far, 2),
        }));
    }
    let total_assets = Money::sum(assets.iter().map(|item| &item.balance));
    let total_debts = Money::sum(debts.iter().map(|item| &item.balance));
    let shock = request.current_rate_shock.over(&Money::from_i64(100));
    let interest = a_year.times(&shock);
    let both = weighted(assets).zip(weighted(debts));
    let exposed = both.map(|(assets, debts)| assets.minus(&debts));
    let gap = exposed
        .as_ref()
        .and_then(|exposed| ratio(exposed, &total_assets));
    let worth = exposed
        .as_ref()
        .map(|exposed| exposed.times(&shock).negate());
    let rating = ratio(&interest.abs(), &total_assets).map(|part| {
        if part < hundredths(5) {
            "LOW"
        } else if part < hundredths(10) {
            "MEDIUM"
        } else {
            "HIGH"
        }
    });
    Ok(json!({
        "company_id": request.company_id,
        "total_sensitive_assets": text(&total_assets, 2),
        "total_sensitive_liabilities": text(&total_debts, 2),
        "gap_analysis": gaps,
        "rate_sensitivity_nii": text(&interest, 2),
        "economic_value_change": text_or_null(worth.as_ref(), 2),
        "duration_gap": text_or_null(gap.as_ref(), 4),
        "earnings_at_risk": text(&interest.abs(), 2),
        "risk_rating": rating,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fund() -> Value {
        json!({
            "fund_id": "F1", "fund_name": "Growth", "benchmark_return": "0.06",
            "holdings": [
                { "holding_id": "H3", "security_name": "Gamma", "shares": 10, "price": 100 },
                { "holding_id": "H1", "security_name": "Alpha", "shares": 100, "price": 50 },
                { "holding_id": "H2", "security_name": "Beta", "shares": 200, "price": 25 },
            ],
        })
    }

    #[test]
    fn a_fund_that_did_not_send_its_return_has_none() {
        let out = fund_from_json(&fund()).unwrap();
        assert_eq!(out["fund_metrics"]["total_nav"], "11000.00");
        // the parts are rounded one by one and still make a whole
        assert_eq!(out["fund_metrics"]["top10_weight"], "100.00");
        let names: Vec<_> = (0..3)
            .map(|n| out["top_holdings"][n]["holding_id"].clone())
            .collect();
        assert_eq!(names, ["H1", "H2", "H3"]);
        assert_eq!(out["top_holdings"][2]["weight"], "9.09");
        for figure in [
            "fund_return",
            "alpha",
            "tracking_error",
            "information_ratio",
        ] {
            assert!(out["performance_metrics"][figure].is_null(), "{figure}");
        }
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_fund_is_compared_with_the_market() {
        let mut asked = fund();
        asked["fund_return"] = json!("0.045");
        asked["tracking_error"] = json!("0.03");
        let out = &fund_from_json(&asked).unwrap();
        assert_eq!(out["performance_metrics"]["alpha"], "-1.50");
        assert_eq!(out["performance_metrics"]["information_ratio"], "-0.5000");
        assert_eq!(
            out["recommendations"][1],
            "Negative alpha - review investment strategy"
        );
    }

    fn investments(correlation: Value) -> Result<Value, String> {
        portfolio_from_json(&json!({
            "company_id": "C1", "risk_free_rate": "0.03", "correlation": correlation,
            "investments": [
                { "asset_type": "equity", "current_value": 600, "cost_basis": 500, "expected_return": "0.09",
                  "volatility": "0.18" },
                { "asset_type": "bond", "current_value": 400, "cost_basis": 450, "expected_return": "0.04",
                  "volatility": "0.06" },
            ],
        }))
    }

    #[test]
    fn a_portfolio_is_as_risky_as_its_parts_move_together() {
        let apart = investments(json!(0)).unwrap();
        assert_eq!(apart["portfolio_summary"]["total_return_pct"], "5.26");
        assert_eq!(apart["allocation_analysis"][1]["gain"], "-50.00");
        assert_eq!(apart["risk_metrics"]["portfolio_return"], "7.00");
        assert_eq!(apart["risk_metrics"]["portfolio_volatility"], "11.06");
        assert_eq!(apart["risk_metrics"]["sharpe_ratio"], "0.3616");
        // 0.6 of 18% and 0.4 of 6%
        let together = investments(Value::Null).unwrap();
        assert_eq!(together["risk_metrics"]["portfolio_volatility"], "13.20");
        assert_eq!(together["risk_metrics"]["sharpe_ratio"], "0.3030");
        assert!(investments(json!("1.1"))
            .unwrap_err()
            .contains("correlation"));
    }

    #[test]
    fn an_empty_portfolio_has_no_rates() {
        let out = portfolio_from_json(&json!({ "investments": [], "risk_free_rate": 0 })).unwrap();
        assert!(out["risk_metrics"]["sharpe_ratio"].is_null());
        assert!(out["portfolio_summary"]["total_return_pct"].is_null());
        assert_eq!(out["recommendations"], json!([]));
    }

    fn rates(durations: bool) -> Value {
        let item = |id: &str, balance: i64, bucket: &str, duration: &str| {
            let mut item = json!({ "item_id": id, "balance": balance, "repricing_bucket": bucket });
            if durations {
                item["duration"] = json!(duration);
            }
            item
        };
        json!({
            "company_id": "C1", "current_rate_shock": 2,
            "rate_sensitive_assets": [item("A1", 1000, "0-3m", "0.2"), item("A2", 500, "1-2y", "1.5")],
            "rate_sensitive_liabilities": [item("L1", 800, "0-3m", "0.1"), item("L2", 300, "5y+", "6")],
        })
    }

    #[test]
    fn next_years_interest_goes_by_the_gaps_within_a_year() {
        let out = rates_from_json(&rates(false)).unwrap();
        assert_eq!(out["gap_analysis"][0]["net_gap"], "200.00");
        assert_eq!(out["gap_analysis"][3]["cumulative_gap"], "700.00");
        assert_eq!(out["gap_analysis"][5]["net_gap"], "-300.00");
        assert_eq!(out["gap_analysis"][5]["cumulative_gap"], "400.00");
        // two percent of 200, not of 400
        assert_eq!(out["rate_sensitivity_nii"], "4.00");
        assert_eq!(out["earnings_at_risk"], "4.00");
        assert_eq!(out["risk_rating"], "LOW");
        assert!(out["duration_gap"].is_null() && out["economic_value_change"].is_null());
    }

    #[test]
    fn the_worth_of_the_company_goes_by_the_durations() {
        let out = rates_from_json(&rates(true)).unwrap();
        // assets 200 + 750, debts 80 + 1800: the debts lose more, so a higher rate is a gain
        assert_eq!(out["duration_gap"], "-0.6200");
        assert_eq!(out["economic_value_change"], "18.60");
    }

    #[test]
    fn an_item_with_another_time_is_refused() {
        let mut asked = rates(false);
        asked["rate_sensitive_assets"][1]["repricing_bucket"] = json!("7-9m");
        assert!(rates_from_json(&asked).unwrap_err().contains("A2"));
    }
}
