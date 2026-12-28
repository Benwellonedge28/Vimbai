//! What investments earned for the risk that was taken.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{as_sent, ratio, read, text, text_or_null};
use vimbai_common::Money;

fn mean(of: &[Money]) -> Money {
    Money::sum(of).over(&Money::from_u64(of.len() as u64))
}

/// How far the figures are from their mean, squared, on average over all of them. There has to be one.
fn variance(of: &[Money]) -> Money {
    let middle = mean(of);
    let squares: Vec<Money> = of.iter().map(|one| one.minus(&middle).pow(2)).collect();
    mean(&squares)
}

fn root(of: &Money) -> Money {
    of.square_root().unwrap_or_default()
}

/// How far a mix of assets moves around its mean. It takes what the whole mix earned on every date, so assets that move against each
/// other calm it down as much as they really did.
pub(crate) fn spread_of(weights: &[Money], series: &[&[Money]]) -> Result<Money, String> {
    let dates = series.first().map_or(0, |first| first.len());
    if dates == 0 || series.iter().any(|returns| returns.len() != dates) {
        return Err("every asset needs a return for each of the same dates".to_string());
    }
    let together: Vec<Money> = (0..dates)
        .map(|at| {
            Money::sum(
                &weights
                    .iter()
                    .zip(series)
                    .map(|(weight, returns)| weight.times(&returns[at]))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    Ok(root(&variance(&together)))
}

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    id: String,
    #[serde(default)]
    name: String,
    expected_return: Option<Money>,
    beta: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct RiskRequest {
    #[serde(default)]
    company_id: String,
    assets: Vec<Asset>,
    benchmark_return: Money,
    risk_free_rate: Money,
    #[serde(default)]
    returns_data: Vec<Vec<Money>>,
    /// The dates of the returns, for each asset. When they are sent they have to be the same for all.
    #[serde(default)]
    return_dates: Vec<Vec<String>>,
    #[serde(default)]
    benchmark_returns: Vec<Money>,
    #[serde(default)]
    weights: Vec<Money>,
}

/// What each asset earned for its risk, and what all of them together did.
///
/// - what an asset is expected to earn is the mean of its `returns_data`, or `expected_return` when it has none;
/// - Sharpe takes what it earned above the rate without a risk over how far it moved, Sortino over how far the losses went, and
///   Treynor over how it moves with the market. Alpha is what it earned above what its beta asks for;
/// - the information ratio needs `benchmark_returns` on the same dates: the mean difference over how far the difference moved;
/// - all of them together weigh the same, or as `weights` says, which come to 1;
/// - without returns there is no risk to show. Until 2026-12-26 a variance of 0.02 was made up, the risk of all together was eight
///   tenths of the mean, and four fixed points stood in `efficient_frontier`. There is none now, because nothing looks for one.
pub fn analyse_from_json(payload: &Value) -> Result<Value, String> {
    let request: RiskRequest = read(payload)?;
    let assets = &request.assets;
    if assets.is_empty() {
        return Err("assets is required".to_string());
    }
    let series = &request.returns_data;
    if series.len() > assets.len() {
        return Err("returns_data has more rows than there are assets".to_string());
    }
    let dates = &request.return_dates;
    if !dates.is_empty()
        && (dates.len() != series.len()
            || dates
                .iter()
                .zip(series)
                .any(|(on, of)| *on != dates[0] || on.len() != of.len()))
    {
        return Err("the returns have to be from the same dates for every asset".to_string());
    }
    let one = Money::from_i64(1);
    let weights = if request.weights.is_empty() {
        vec![one.over(&Money::from_u64(assets.len() as u64)); assets.len()]
    } else {
        let wrong = request.weights.len() != assets.len() || Money::sum(&request.weights) != one;
        if wrong || request.weights.iter().any(Money::is_negative) {
            return Err(
                "weights needs one for every asset, none below zero, and they have to come to 1"
                    .to_string(),
            );
        }
        request.weights.clone()
    };

    let free = &request.risk_free_rate;
    let mut missing = Vec::new();
    let mut earned = Vec::with_capacity(assets.len());
    let mut metrics = Vec::with_capacity(assets.len());
    for (at, asset) in assets.iter().enumerate() {
        let returns = series.get(at).map_or(&[][..], Vec::as_slice);
        let has = !returns.is_empty();
        if !has {
            missing.push(format!("returns_data of {}", asset.id));
        }
        let expected = if has {
            Some(mean(returns))
        } else {
            asset.expected_return.clone()
        };
        let moved = has.then(|| variance(returns));
        let spread = moved.as_ref().map(root);
        let losses: Vec<Money> = returns
            .iter()
            .filter(|one| one.is_negative())
            .map(|one| one.pow(2))
            .collect();
        let losses = (!losses.is_empty()).then(|| root(&mean(&losses)));
        let above = expected.as_ref().map(|expected| expected.minus(free));
        let over = |by: Option<&Money>| {
            text_or_null(
                above
                    .as_ref()
                    .zip(by)
                    .and_then(|(above, by)| ratio(above, by))
                    .as_ref(),
                4,
            )
        };
        let asked = asset.beta.times(&request.benchmark_return.minus(free));
        let alpha = above.as_ref().map(|above| above.minus(&asked));
        let information = (has && returns.len() == request.benchmark_returns.len()).then(|| {
            let apart: Vec<Money> = returns
                .iter()
                .zip(&request.benchmark_returns)
                .map(|(of, market)| of.minus(market))
                .collect();
            ratio(&mean(&apart), &root(&variance(&apart)))
        });
        metrics.push(json!({
            "asset_id": asset.id,
            "asset_name": asset.name,
            "expected_return": text_or_null(expected.as_ref(), 4),
            "standard_deviation": text_or_null(spread.as_ref(), 4),
            "variance": text_or_null(moved.as_ref(), 6),
            "sharpe_ratio": over(spread.as_ref()),
            "sortino_ratio": over(losses.as_ref()),
            "treynor_ratio": over(Some(&asset.beta)),
            "beta": as_sent(&asset.beta),
            "alpha": text_or_null(alpha.as_ref(), 4),
            "information_ratio": text_or_null(information.flatten().as_ref(), 4),
        }));
        earned.push(expected);
    }
    if request.benchmark_returns.is_empty() {
        missing.push("benchmark_returns".to_string());
    }

    let all: Option<Vec<Money>> = earned.into_iter().collect();
    let expected = all.map(|all| {
        Money::sum(
            &all.iter()
                .zip(&weights)
                .map(|(of, weight)| of.times(weight))
                .collect::<Vec<_>>(),
        )
    });
    let rows: Vec<&[Money]> = series.iter().map(Vec::as_slice).collect();
    let risk = if rows.len() == assets.len() && rows.iter().all(|row| !row.is_empty()) {
        Some(spread_of(&weights, &rows)?)
    } else {
        None
    };
    let sharpe = expected
        .as_ref()
        .zip(risk.as_ref())
        .and_then(|(expected, risk)| ratio(&expected.minus(free), risk));
    Ok(json!({
        "company_id": request.company_id,
        "risk_return_metrics": metrics,
        "weights": weights.iter().map(|weight| text(weight, 4)).collect::<Vec<_>>(),
        "portfolio_expected_return": text_or_null(expected.as_ref(), 4),
        "portfolio_risk": text_or_null(risk.as_ref(), 4),
        "portfolio_sharpe_ratio": text_or_null(sharpe.as_ref(), 4),
        "efficient_frontier": Value::Null,
        "missing_figures": missing,
        "recommendations": [
            "Consider assets with higher Sharpe ratios",
            "Monitor Sortino ratio for downside risk",
            "Review beta against market movements",
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(returns: Value) -> Value {
        json!({ "assets": [{ "id": "A", "beta": 1.5 }, { "id": "B", "beta": 0.5 }], "benchmark_return": 0.06,
                "risk_free_rate": 0.02, "returns_data": returns })
    }

    #[test]
    fn what_an_asset_earned_for_its_risk() {
        let mut asked = asked(json!([["0.10", "-0.02"], ["0.03", "0.01"]]));
        asked["benchmark_returns"] = json!(["0.04", "0.00"]);
        let out = analyse_from_json(&asked).unwrap();
        assert_eq!(
            out["risk_return_metrics"][0],
            json!({ "asset_id": "A", "asset_name": "", "expected_return": "0.0400", "standard_deviation": "0.0600",
                    "variance": "0.003600", "sharpe_ratio": "0.3333", "sortino_ratio": "1.0000", "treynor_ratio": "0.0133",
                    "beta": "1.50", "alpha": "-0.0400", "information_ratio": "0.5000" })
        );
        assert!(out["risk_return_metrics"][1]["sortino_ratio"].is_null());
        assert_eq!(out["missing_figures"], json!([]));
    }

    #[test]
    fn assets_that_move_against_each_other_have_no_risk_together() {
        let out = analyse_from_json(&asked(json!([["0.1", "-0.1"], ["-0.1", "0.1"]]))).unwrap();
        assert_eq!(out["portfolio_risk"], "0.0000");
        assert!(out["portfolio_sharpe_ratio"].is_null());
        let mut more = asked(json!([["0.1", "-0.1"], ["-0.1", "0.1"]]));
        more["weights"] = json!(["0.75", "0.25"]);
        assert_eq!(
            analyse_from_json(&more).unwrap()["portfolio_risk"],
            "0.0500"
        );
        more["weights"] = json!(["0.75", "0.35"]);
        assert!(analyse_from_json(&more).is_err());
    }

    #[test]
    fn returns_from_other_dates_are_refused() {
        let mut dated = asked(json!([[1, 2], [1, 2]]));
        dated["return_dates"] = json!([["2026-01-31", "2026-02-28"], ["2026-01-31", "2026-02-28"]]);
        assert!(analyse_from_json(&dated).is_ok());
        dated["return_dates"][1][1] = json!("2026-03-31");
        assert!(analyse_from_json(&dated)
            .unwrap_err()
            .contains("same dates"));
        assert!(analyse_from_json(&asked(json!([[1, 2], [1]]))).is_err());
    }

    #[test]
    fn without_returns_there_is_no_risk_to_show() {
        let mut none = asked(json!([]));
        none["assets"][0]["expected_return"] = json!(0.1);
        let out = analyse_from_json(&none).unwrap();
        let first = &out["risk_return_metrics"][0];
        assert!(first["variance"].is_null() && first["sharpe_ratio"].is_null());
        assert_eq!(first["expected_return"], "0.1000");
        assert_eq!(first["alpha"], "0.0200");
        assert!(out["portfolio_risk"].is_null() && out["portfolio_expected_return"].is_null());
        assert_eq!(
            out["missing_figures"],
            json!([
                "returns_data of A",
                "returns_data of B",
                "benchmark_returns"
            ])
        );
    }
}
