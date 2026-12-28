//! Hedges with futures, hedges of what a company buys and sells, and what a change of the interest rate does to its debt.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct FuturePosition {
    pub future_id: String,
    #[serde(default)]
    pub contract_month: String,
    /// How many contracts. Below zero when they were sold.
    pub position_size: Money,
    pub entry_price: Money,
    pub current_price: Money,
    /// How much one contract is for.
    pub contract_size: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FuturesHedgingRequest {
    #[serde(default)]
    pub company_id: String,
    pub positions: Vec<FuturePosition>,
    pub spot_exposure: Money,
    pub target_hedge_ratio: Money,
    /// How far the future and what it covers can drift apart, as a part of 1.
    pub basis_risk: Money,
}

/// `/analyze` of the futures.
///
/// - the hedge ratio is what the contracts are for, bought less sold, as a part of the exposure. Which of the two covers it
///   is not looked at: one that points the wrong way gives a ratio below zero;
/// - the best ratio is the target, and never more than 95%;
/// - what is lost in a day in a bad case is the size of the contracts times the basis risk.
///
/// Until 2026-12-26 a hedge that was too large was never told to become smaller.
pub fn analyze_futures_hedge(req: &FuturesHedgingRequest) -> Value {
    let hundred = Money::from_i64(100);
    let mut covered = Money::zero();
    let mut lines = Vec::new();
    for position in &req.positions {
        let size = position.position_size.times(&position.contract_size);
        let gained = position
            .current_price
            .minus(&position.entry_price)
            .times(&size);
        let paid = size.abs().times(&position.entry_price);
        lines.push(json!({
            "future_id": position.future_id,
            "contract_month": position.contract_month,
            "position_size": position.position_size,
            "entry_price": position.entry_price,
            "current_price": position.current_price,
            "contract_value": text(&size, 2),
            "unrealized_pnl": text(&gained, 2),
            "pnl_percentage": text_or_null(percent(&gained, &paid).as_ref(), 4),
            "daily_var": text(&size.abs().times(&req.basis_risk), 2),
        }));
        covered = covered.plus(&size);
    }
    let covers = ratio(&covered, &req.spot_exposure);
    let most = hundredths(95);
    let best = if req.target_hedge_ratio < most {
        &req.target_hedge_ratio
    } else {
        &most
    };
    let missing = req.spot_exposure.times(best).minus(&covered);

    let mut recommendations = Vec::new();
    if let Some(covers) = &covers {
        let apart = covers.minus(&req.target_hedge_ratio).abs();
        if apart > hundredths(10) {
            let apart = apart.times(&hundred).to_fixed(2);
            recommendations.push(format!("Hedge ratio deviates from target by {apart}%"));
        }
    }
    if req.basis_risk > hundredths(2) {
        recommendations.push("Basis risk is elevated - monitor spread closely".to_string());
    }
    if missing > Money::zero() {
        let missing = missing.to_fixed(0);
        recommendations.push(format!(
            "Add {missing} notional to reach optimal hedge ratio"
        ));
    } else if missing.is_negative() {
        let extra = missing.abs().to_fixed(0);
        recommendations.push(format!(
            "Reduce {extra} notional to reach optimal hedge ratio"
        ));
    }
    json!({
        "company_id": req.company_id,
        "position_analysis": lines,
        "hedge_effectiveness": {
            "current_ratio": text_or_null(covers.as_ref(), 4),
            "target_ratio": req.target_hedge_ratio,
            "effectiveness": text(&Money::from_i64(1).minus(&req.basis_risk).times(&hundred), 2),
            "basis_risk": text(&req.basis_risk.times(&hundred), 2),
        },
        "optimal_hedge_ratio": text(best, 4),
        "recommendations": recommendations,
    })
}

pub fn futures_from_json(payload: &Value) -> Result<Value, String> {
    Ok(analyze_futures_hedge(&read(payload)?))
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommodityExposure {
    pub commodity: String,
    #[serde(default)]
    pub exposure_type: String,
    pub volume: Money,
    #[serde(default)]
    pub unit: String,
    pub current_price: Money,
    pub budget_price: Money,
    /// The swing of a year, as a part of 1.
    pub volatility: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommodityHedgingRequest {
    #[serde(default)]
    pub company_id: String,
    pub exposures: Vec<CommodityExposure>,
    pub hedge_ratio: Money,
    /// The price in the budget for each commodity. It goes before the one in the exposure.
    #[serde(default)]
    pub budget_rate: BTreeMap<String, Money>,
}

/// `/analyze` of what a company buys and sells.
///
/// - above a swing of 25% the plan is futures, and options below;
/// - a hedge costs 15% of the swing;
/// - the protection level is the price less its swing, and never below zero.
///
/// Until 2026-12-26 the budget came from `budget_rate` and the risk from the price in the exposure, so one line could be
/// over and under its budget at once.
pub fn analyze_commodity_hedge(req: &CommodityHedgingRequest) -> Value {
    let hundred = Money::from_i64(100);
    let one = Money::from_i64(1);
    let mut lines = Vec::new();
    let mut plan = Vec::new();
    let (mut costs, mut planned) = (Money::zero(), Money::zero());
    for exposure in &req.exposures {
        let price = &exposure.current_price;
        let budget = req
            .budget_rate
            .get(&exposure.commodity)
            .unwrap_or(&exposure.budget_price);
        let value = exposure.volume.times(price);
        let in_budget = exposure.volume.times(budget);
        let more = price.minus(budget);
        lines.push(json!({
            "commodity": exposure.commodity,
            "exposure_type": exposure.exposure_type,
            "volume": exposure.volume,
            "unit": exposure.unit,
            "current_price": price,
            "exposure_value": text(&value, 2),
            "budget_price": budget,
            "budget_value": text(&in_budget, 2),
            "volatility": text(&exposure.volatility.times(&hundred), 2),
            "upside_risk": text(&more.max_zero().times(&exposure.volume), 2),
            "downside_risk": text(&more.negate().max_zero().times(&exposure.volume), 2),
        }));
        let hedged = exposure.volume.times(&req.hedge_ratio);
        let cost = hedged
            .times(price)
            .times(&exposure.volatility)
            .times(&hundredths(15));
        let protected = price.times(&one.minus(&exposure.volatility)).max_zero();
        plan.push(json!({
            "commodity": exposure.commodity,
            "hedge_type": if exposure.volatility > hundredths(25) { "Futures" } else { "Options" },
            "hedge_volume": text(&hedged, 2),
            "hedge_percentage": text(&req.hedge_ratio.times(&hundred), 2),
            "estimated_cost": text(&cost, 2),
            "protection_level": text(&protected, 2),
        }));
        costs = costs.plus(&value);
        planned = planned.plus(&in_budget);
    }
    let over = costs.minus(&planned);
    let mut recommendations = Vec::new();
    if over > planned.times(&hundredths(10)) {
        recommendations.push("Commodity costs significantly over budget - increase hedges");
    }
    if req.hedge_ratio < hundredths(50) {
        recommendations.push("Low hedge ratio - consider increasing coverage");
    }
    if req
        .exposures
        .iter()
        .any(|exposure| exposure.volatility > hundredths(30))
    {
        recommendations.push("High volatility commodities need options-based hedging");
    }
    let status = if over > Money::zero() {
        "Over Budget"
    } else if over.is_zero() {
        "On Budget"
    } else {
        "Under Budget"
    };
    json!({
        "company_id": req.company_id,
        "exposure_analysis": lines,
        "hedge_plan": plan,
        "budget_impact": {
            "total_exposure": text(&costs, 2),
            "budget_value": text(&planned, 2),
            "variance": text(&over, 2),
            "variance_pct": text_or_null(percent(&over, &planned).as_ref(), 2),
            "status": status,
        },
        "recommendations": recommendations,
    })
}

pub fn commodities_from_json(payload: &Value) -> Result<Value, String> {
    Ok(analyze_commodity_hedge(&read(payload)?))
}

#[derive(Debug, Clone, Deserialize)]
pub struct DebtExposure {
    #[serde(default)]
    pub debt_id: String,
    pub principal: Money,
    #[serde(default)]
    pub rate_type: String,
    pub maturity_years: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InterestRateHedgingRequest {
    #[serde(default)]
    pub company_id: String,
    pub exposures: Vec<DebtExposure>,
    pub total_debt: Money,
    /// The part of it whose interest moves with the market.
    pub variable_debt: Money,
    /// Changes of the rate to look at, as parts of 1: 0.01 is one percent more.
    pub rate_shock_scenarios: Vec<Money>,
    pub yield_curve_slope: Money,
    /// What the company earns in a year before interest, tax and write-offs. Without it nobody can say how much of it a
    /// change takes.
    #[serde(default)]
    pub ebitda: Option<Money>,
}

/// `/analyze` of the interest on the debt.
///
/// - a change of the rate costs that much of the variable debt in a year;
/// - above 60% of variable debt there is advice to fix 30% of it, at 5% plus twice the slope of the curve;
/// - when the debt ends within two years on average there is advice to make 20% of it longer, at 5% plus the slope. A debt
///   counts for its size.
///
/// Until 2026-12-26 `ebitda_impact_pct` was the part of the debt, not of the earnings.
pub fn analyze_interest_rate_hedge(req: &InterestRateHedgingRequest) -> Value {
    let variable = ratio(&req.variable_debt, &req.total_debt).unwrap_or_else(Money::zero);
    let one = Money::from_i64(1);
    let hundred = Money::from_i64(100);
    let five = hundredths(5);
    let shocks: Vec<Value> = req
        .rate_shock_scenarios
        .iter()
        .map(|shock| {
            let more = req.variable_debt.times(shock);
            let of_earnings = req
                .ebitda
                .as_ref()
                .and_then(|earned| percent(&more, earned));
            json!({
                "rate_shock_bp": text(&shock.times(&Money::from_i64(10_000)), 0),
                "additional_annual_cost": text(&more, 2),
                "monthly_impact": text(&more.over(&Money::from_i64(12)), 2),
                "ebitda_impact_pct": text_or_null(of_earnings.as_ref(), 2),
            })
        })
        .collect();

    let principal = Money::sum(req.exposures.iter().map(|debt| &debt.principal));
    let years = req.exposures.iter().fold(Money::zero(), |sum, debt| {
        sum.plus(&debt.principal.times(&debt.maturity_years))
    });
    // without a debt there is nothing that ends too soon
    let ends = ratio(&years, &principal);
    let within = |half_years: i64| {
        let limit = hundredths(50 * half_years);
        ends.as_ref().is_some_and(|ends| *ends < limit)
    };

    let mut actions = Vec::new();
    if variable > hundredths(60) {
        actions.push(json!({
            "action": "FIX",
            "amount": text(&req.variable_debt.times(&hundredths(30)), 2),
            "instrument": "Interest Rate Swap",
            "target_rate": text(&five.plus(&req.yield_curve_slope.times(&Money::from_i64(2))), 4),
            "tenor": "3 years",
        }));
    }
    if within(4) {
        actions.push(json!({
            "action": "EXTEND",
            "amount": text(&req.total_debt.times(&hundredths(20)), 2),
            "instrument": "Fixed Rate Bond",
            "target_rate": text(&five.plus(&req.yield_curve_slope), 4),
            "tenor": "5 years",
        }));
    }
    let mut recommendations = Vec::new();
    if variable > hundredths(70) {
        recommendations.push("High variable rate exposure - consider swapping to fixed");
    }
    if within(3) {
        recommendations.push("Short debt maturity - extend to reduce refinancing risk");
    }
    json!({
        "company_id": req.company_id,
        "exposure_summary": {
            "total_debt": text(&req.total_debt, 2),
            "variable_debt": text(&req.variable_debt, 2),
            "fixed_debt": text(&req.total_debt.minus(&req.variable_debt), 2),
            "variable_debt_pct": text(&variable.times(&hundred), 2),
            "fixed_debt_pct": text(&one.minus(&variable).times(&hundred), 2),
        },
        "sensitivity_analysis": shocks,
        "hedge_recommendations": actions,
        "recommendations": recommendations,
    })
}

pub fn interest_from_json(payload: &Value) -> Result<Value, String> {
    Ok(analyze_interest_rate_hedge(&read(payload)?))
}
