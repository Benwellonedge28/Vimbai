//! How money is spread over kinds of investments.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use vimbai_common::figures::{
    above_zero, as_sent, hundredths, not_below_zero, ratio, read, text, text_or_null, Lines,
};
use vimbai_common::Money;

use crate::risk_return::spread_of;

/// The kinds, and how many hundredths of the money each should have.
fn target(profile: &str) -> (&'static str, [(&'static str, i64); 4]) {
    let (name, parts) = match profile {
        "conservative" => ("conservative", [30, 50, 15, 5]),
        "aggressive" => ("aggressive", [70, 20, 5, 5]),
        _ => ("moderate", [50, 35, 10, 5]),
    };
    let [equities, bonds, cash, alternatives] = parts;
    (
        name,
        [
            ("equities", equities),
            ("bonds", bonds),
            ("cash", cash),
            ("alternatives", alternatives),
        ],
    )
}

#[derive(Debug, Clone, Deserialize)]
struct MixRequest {
    #[serde(default)]
    company_id: String,
    #[serde(default)]
    investor_profile: String,
    current_portfolio: Map<String, Value>,
    total_portfolio_value: Money,
}

/// How far the money is from where the profile of the investor would have it.
///
/// - a profile that is not known counts as `moderate`, and `profile_used` says so;
/// - `rebalance_amount` is what to add to a kind, or to take off when it is below zero. Something that is none of the four kinds is
///   named in `other_holdings` and moved nowhere;
/// - the tactical part is 1.05 times the target for an aggressive investor and 0.95 times for any other. All of it is in hundredths.
///   It comes to 105 or 95 and not to 100: five are borrowed, or not yet placed. `tactical_total` shows it. Until 2026-12-26 only
///   the aggressive part was in hundredths, and the others were a hundred times too low;
/// - moving is needed when the differences come to more than 5 hundredths.
pub fn mix_from_json(payload: &Value) -> Result<Value, String> {
    let request: MixRequest = read(payload)?;
    above_zero(&request.total_portfolio_value, "total_portfolio_value")?;
    let held = Lines::of(&request.current_portfolio);
    let (profile, targets) = target(&request.investor_profile);
    let tilt = hundredths(if profile == "aggressive" { 105 } else { 95 });
    let hundred = Money::from_i64(100);
    let (mut results, mut apart) = (Vec::new(), Money::zero());
    let (mut strategic, mut tactical) = (Map::new(), Map::new());
    for (kind, part) in targets {
        let part = Money::from_i64(part);
        let has = held.read(kind)?.unwrap_or_default();
        let now = has.times(&hundred).over(&request.total_portfolio_value);
        let away = now.minus(&part).abs();
        let move_by = request
            .total_portfolio_value
            .times(&part)
            .over(&hundred)
            .minus(&has);
        results.push(json!({
            "asset_class": kind,
            "current_allocation": text(&now, 2),
            "target_allocation": text(&part, 2),
            "deviation": text(&away, 2),
            "rebalance_amount": text(&move_by, 2),
        }));
        apart = apart.plus(&away);
        strategic.insert(kind.to_string(), text(&part, 2));
        tactical.insert(kind.to_string(), text(&part.times(&tilt), 2));
    }
    let known = |name: &String| targets.iter().any(|(kind, _)| kind == name);
    let others: Vec<&String> = request
        .current_portfolio
        .keys()
        .filter(|name| !known(name))
        .collect();
    Ok(json!({
        "company_id": request.company_id,
        "investor_profile": request.investor_profile,
        "profile_used": profile,
        "allocation_results": results,
        "other_holdings": others,
        "total_deviation": text(&apart, 2),
        "rebalancing_required": apart > Money::from_i64(5),
        "strategic_allocation": strategic,
        "tactical_allocation": tactical,
        "tactical_total": text(&tilt.times(&hundred), 2),
        "recommendations": [
            "Rebalance if deviation exceeds 5%",
            "Review allocation quarterly",
            "Consider tax implications of rebalancing",
        ],
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    market_value: Money,
    expected_return: Option<Money>,
    #[serde(default)]
    returns: Vec<Money>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Constraints {
    max_weight: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
struct PortfolioRequest {
    #[serde(default)]
    company_id: String,
    risk_free_rate: Money,
    target_return: Option<Money>,
    #[serde(default)]
    constraints: Constraints,
    assets: Vec<Asset>,
}

/// The same amount in every asset, and what that would earn.
///
/// - this spreads and does not look for the best mix, so there is no `efficient_frontier`. Until 2026-12-26 four fixed points stood
///   there, the same for every portfolio, and the risk was always 0.15;
/// - the risk comes from the past `returns` of the assets, which have to be as many for each and from the same dates;
/// - `within_max_weight` and `reaches_target_return` say whether what the caller asked for is met. They are null when it was not asked
///   or cannot be known.
pub fn portfolio_from_json(payload: &Value) -> Result<Value, String> {
    let request: PortfolioRequest = read(payload)?;
    let assets = &request.assets;
    if assets.is_empty() {
        return Err("assets is required".to_string());
    }
    for asset in assets {
        not_below_zero(&asset.market_value, "market_value")?;
    }
    let count = Money::from_u64(assets.len() as u64);
    let total = Money::sum(assets.iter().map(|asset| &asset.market_value));
    let equal = Money::from_i64(1).over(&count);
    let rows: Vec<Value> = assets
        .iter()
        .map(|asset| {
            json!({
                "asset_id": asset.id,
                "asset_name": asset.name,
                "current_weight": text_or_null(ratio(&asset.market_value, &total).as_ref(), 4),
                "optimal_weight": text(&equal, 4),
                "target_allocation": text(&Money::from_i64(100).over(&count), 2),
                "adjustment_needed": text(&total.over(&count).minus(&asset.market_value), 2),
            })
        })
        .collect();
    let mut missing: Vec<String> = Vec::new();
    for asset in assets {
        let id = &asset.id;
        missing.extend(
            asset
                .expected_return
                .is_none()
                .then(|| format!("expected_return of {id}")),
        );
        missing.extend(asset.returns.is_empty().then(|| format!("returns of {id}")));
    }
    let expected: Option<Vec<Money>> = assets
        .iter()
        .map(|asset| asset.expected_return.clone())
        .collect();
    let expected = expected.map(|all| Money::sum(&all).over(&count));
    let series: Vec<&[Money]> = assets
        .iter()
        .map(|asset| asset.returns.as_slice())
        .collect();
    let risk = if series.iter().any(|returns| returns.is_empty()) {
        None
    } else {
        Some(spread_of(&vec![equal.clone(); assets.len()], &series)?)
    };
    let above = expected
        .as_ref()
        .map(|expected| expected.minus(&request.risk_free_rate));
    let sharpe = above
        .as_ref()
        .zip(risk.as_ref())
        .and_then(|(above, risk)| ratio(above, risk));
    let reaches = expected
        .as_ref()
        .zip(request.target_return.as_ref())
        .map(|(expected, target)| expected >= target);
    // one part in so many is within the most when so many of the most come to 1
    let within = request
        .constraints
        .max_weight
        .as_ref()
        .map(|most| most.times(&count) >= Money::from_i64(1));
    Ok(json!({
        "company_id": request.company_id,
        "method": "equal_weights",
        "optimized_allocations": rows,
        "risk_free_rate": as_sent(&request.risk_free_rate),
        "expected_return": text_or_null(expected.as_ref(), 4),
        "expected_risk": text_or_null(risk.as_ref(), 4),
        "sharpe_ratio": text_or_null(sharpe.as_ref(), 4),
        "within_max_weight": within,
        "reaches_target_return": reaches,
        "efficient_frontier": Value::Null,
        "missing_figures": missing,
        "recommendations": [
            "Rebalance portfolio to optimal weights",
            "Monitor Sharpe ratio regularly",
            "Consider risk-adjusted returns",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix(profile: &str) -> Value {
        let held = json!({ "equities": 600, "bonds": 300, "cash": 100 });
        mix_from_json(&json!({ "investor_profile": profile, "current_portfolio": held, "total_portfolio_value": 1000 })).unwrap()
    }

    #[test]
    fn what_to_move_for_a_profile() {
        let out = mix("moderate");
        assert_eq!(
            out["allocation_results"][0],
            json!({ "asset_class": "equities", "current_allocation": "60.00", "target_allocation": "50.00",
                    "deviation": "10.00", "rebalance_amount": "-100.00" })
        );
        assert_eq!(out["total_deviation"], "20.00");
        assert_eq!(out["rebalancing_required"], true);
        assert_eq!(
            mix("bold")["strategic_allocation"],
            out["strategic_allocation"]
        );
        assert_eq!(mix("bold")["profile_used"], "moderate");
    }

    #[test]
    fn the_tactical_part_is_in_hundredths_for_everyone() {
        let bold = json!({ "equities": "73.50", "bonds": "21.00", "cash": "5.25", "alternatives": "5.25" });
        assert_eq!(mix("aggressive")["tactical_allocation"], bold);
        assert_eq!(mix("aggressive")["tactical_total"], "105.00");
        let careful = json!({ "equities": "28.50", "bonds": "47.50", "cash": "14.25", "alternatives": "4.75" });
        assert_eq!(mix("conservative")["tactical_allocation"], careful);
        assert_eq!(mix("moderate")["tactical_allocation"]["equities"], "47.50");
        assert_eq!(mix("moderate")["tactical_total"], "95.00");
    }

    #[test]
    fn a_portfolio_of_nothing_is_refused_and_another_kind_is_named() {
        let asked = |held: Value, total: i64| {
            mix_from_json(&json!({ "current_portfolio": held, "total_portfolio_value": total }))
        };
        assert!(asked(json!({}), 0).is_err());
        assert!(asked(json!({ "cash": "x" }), 10)
            .unwrap_err()
            .starts_with("cash"));
        let out = asked(
            json!({ "equities": 50, "bonds": 35, "cash": 10, "alternatives": 5, "land": 0 }),
            100,
        )
        .unwrap();
        assert_eq!(out["rebalancing_required"], false);
        assert_eq!(out["other_holdings"], json!(["land"]));
    }

    #[test]
    fn the_same_in_every_asset() {
        let asset = |id: &str, value: i64, earns: &str, returns: [&str; 2]| json!({ "id": id, "market_value": value, "expected_return": earns, "returns": returns });
        let assets = [
            asset("a", 600, "0.12", ["0.1", "0.3"]),
            asset("b", 400, "0.06", ["0.1", "0.1"]),
        ];
        let asked = json!({ "risk_free_rate": 0.04, "target_return": 0.1, "constraints": { "max_weight": 0.5 }, "assets": assets });
        let out = portfolio_from_json(&asked).unwrap();
        assert_eq!(out["optimized_allocations"][0]["current_weight"], "0.6000");
        assert_eq!(
            out["optimized_allocations"][0]["adjustment_needed"],
            "-100.00"
        );
        assert_eq!(out["expected_return"], "0.0900");
        // 0.1 and 0.2 together are 0.05 away from their middle
        assert_eq!(out["expected_risk"], "0.0500");
        assert_eq!(out["sharpe_ratio"], "1.0000");
        assert_eq!(
            (&out["within_max_weight"], &out["reaches_target_return"]),
            (&json!(true), &json!(false))
        );
        assert!(out["efficient_frontier"].is_null());
    }

    #[test]
    fn a_risk_nobody_sent_is_not_made_up() {
        let assets = json!([{ "id": "a", "market_value": 1, "expected_return": 0.1 }, { "id": "b", "market_value": 2 }, { "id": "c", "market_value": 3 }]);
        let out = portfolio_from_json(
            &json!({ "risk_free_rate": 0, "assets": assets, "constraints": { "max_weight": 0.3 } }),
        )
        .unwrap();
        assert!(
            out["expected_risk"].is_null()
                && out["expected_return"].is_null()
                && out["sharpe_ratio"].is_null()
        );
        assert!(out["reaches_target_return"].is_null());
        assert_eq!(out["within_max_weight"], false);
        assert_eq!(out["missing_figures"][1], "expected_return of b");
        assert!(portfolio_from_json(&json!({ "risk_free_rate": 0, "assets": [] })).is_err());
    }
}
