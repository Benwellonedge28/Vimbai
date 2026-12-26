//! Is there enough cash: day by day, against the costs of a month, and in the way a bank has to show it.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{hundredths, percent, ratio, read, text, text_or_null};

#[derive(Debug, Clone, Deserialize)]
pub struct CashFlow {
    /// `YYYY-MM-DD`.
    pub date: String,
    #[serde(default)]
    pub inflow: Money,
    #[serde(default)]
    pub outflow: Money,
    /// It can be left out. One that is not the inflow less the outflow is refused.
    #[serde(default)]
    pub net: Option<Money>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidityForecastRequest {
    #[serde(default)]
    pub company_id: String,
    pub starting_cash: Money,
    #[serde(default)]
    pub cash_flows: Vec<CashFlow>,
    #[serde(default)]
    pub credit_lines_available: Money,
    #[serde(default)]
    pub minimum_cash_requirement: Money,
}

/// `/forecast`: the cash at the end of every day, and the days it is below the minimum.
///
/// The days are put in order first. `required_credit` is what is missing on that day, and `credit_shortage` is how much of
/// it the credit lines do not cover.
///
/// Until 2026-12-26 the net figure of a day was believed without looking at the other two, and the days were taken in the
/// order they came.
pub fn forecast_liquidity(req: &LiquidityForecastRequest) -> Result<Value, String> {
    let mut flows: Vec<_> = req.cash_flows.iter().collect();
    flows.sort_by(|a, b| a.date.cmp(&b.date));
    let mut cash = req.starting_cash.clone();
    let mut least = cash.clone();
    let mut days = Vec::new();
    let mut gaps = Vec::new();
    for flow in &flows {
        let net = flow.inflow.minus(&flow.outflow);
        if flow.net.as_ref().is_some_and(|sent| *sent != net) {
            return Err(format!(
                "{}: net is not the inflow less the outflow",
                flow.date
            ));
        }
        cash = cash.plus(&net);
        if cash < least {
            least = cash.clone();
        }
        days.push(json!({
            "date": flow.date,
            "inflow": text(&flow.inflow, 2),
            "outflow": text(&flow.outflow, 2),
            "net": text(&net, 2),
            "balance": text(&cash, 2),
        }));
        let missing = req.minimum_cash_requirement.minus(&cash);
        if missing > Money::zero() {
            let uncovered = missing.minus(&req.credit_lines_available).max_zero();
            gaps.push(json!({
                "date": flow.date,
                "shortfall": text(&missing, 2),
                "required_credit": text(&missing, 2),
                "credit_shortage": text(&uncovered, 2),
            }));
        }
    }
    let mut recommendations = Vec::new();
    if least < req.minimum_cash_requirement {
        recommendations.push("Liquidity gap identified - draw on credit facilities");
    }
    if cash < req.starting_cash.times(&hundredths(50)) {
        recommendations.push("Significant cash depletion - monitor closely");
    }
    Ok(json!({
        "company_id": req.company_id,
        "forecast_summary": {
            "starting_cash": text(&req.starting_cash, 2),
            "ending_cash": text(&cash, 2),
            "total_inflows": text(&Money::sum(flows.iter().map(|flow| &flow.inflow)), 2),
            "total_outflows": text(&Money::sum(flows.iter().map(|flow| &flow.outflow)), 2),
            "net_change": text(&cash.minus(&req.starting_cash), 2),
            "min_balance": text(&least, 2),
            "credit_available": text(&req.credit_lines_available, 2),
        },
        "daily_forecast": days,
        "liquidity_gaps": gaps,
        "recommendations": recommendations,
    }))
}

pub fn forecast_from_json(payload: &Value) -> Result<Value, String> {
    forecast_liquidity(&read(payload)?)
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidityRequest {
    #[serde(default)]
    pub company_id: String,
    pub cash: Money,
    #[serde(default)]
    pub marketable_securities: Money,
    #[serde(default)]
    pub credit_facilities_available: Money,
    #[serde(default)]
    pub credit_facilities_total: Money,
    #[serde(default)]
    pub current_assets: Money,
    #[serde(default)]
    pub current_liabilities: Money,
    #[serde(default)]
    pub monthly_fixed_costs: Money,
    #[serde(default)]
    pub monthly_variable_costs: Money,
    /// What comes in at least in a month.
    #[serde(default)]
    pub monthly_min_revenue: Money,
}

/// `/analyze`: how long the money lasts.
///
/// - `coverage_days` is for how many days of costs the liquid means last with nothing coming in. They count the credit that
///   was not used yet, and `cash_coverage_days` does not;
/// - in each scenario a part of the revenue is missing: `monthly_impact` is how much, and `runway_days` is how long the
///   liquid means make up for what the costs are above the revenue that is left. It is null when the revenue still covers
///   the costs;
/// - a figure without something to divide by is null.
///
/// Until 2026-12-26 a loss of revenue was worked out from the costs, and the runway did not look at the revenue that was
/// left.
pub fn analyze_liquidity(req: &LiquidityRequest) -> Value {
    let month = Money::from_i64(30);
    let quickly = req.cash.plus(&req.marketable_securities);
    let liquid = quickly.plus(&req.credit_facilities_available);
    let covered = |by: &Money| ratio(by, &req.current_liabilities);
    let quick = covered(&quickly);
    let limit = &req.credit_facilities_total;
    let used = ratio(&limit.minus(&req.credit_facilities_available), limit);
    let costs = req.monthly_fixed_costs.plus(&req.monthly_variable_costs);
    let days = ratio(&liquid.times(&month), &costs);

    let without = |hundredth: i64| {
        let missing = req.monthly_min_revenue.times(&hundredths(hundredth));
        let short = costs
            .minus(&req.monthly_min_revenue.minus(&missing))
            .max_zero();
        let lasts = ratio(&liquid.times(&month), &short);
        json!({ "monthly_impact": text(&missing, 2), "runway_days": text_or_null(lasts.as_ref(), 2) })
    };
    let below = |days_wanted: i64| {
        let wanted = Money::from_i64(days_wanted);
        days.as_ref().is_some_and(|days| *days < wanted)
    };
    let mut recommendations = Vec::new();
    if below(30) {
        recommendations
            .push("CRITICAL: Less than 30 days liquidity coverage - immediate action required");
    }
    if below(60) {
        recommendations
            .push("WARNING: Coverage below 60 days - consider drawing on credit facilities");
    }
    if used.as_ref().is_some_and(|used| *used > hundredths(80)) {
        recommendations.push("Credit facility utilization above 80% - preserve capacity");
    }
    if quick
        .as_ref()
        .is_some_and(|quick| *quick < Money::from_i64(1))
    {
        recommendations.push("Quick ratio below 1.0 - focus on converting receivables to cash");
    }
    json!({
        "company_id": req.company_id,
        "position": {
            "cash": text(&req.cash, 2),
            "marketable_securities": text(&req.marketable_securities, 2),
            "credit_facilities_available": text(&req.credit_facilities_available, 2),
            "total_liquid_assets": text(&liquid, 2),
        },
        "liquidity_ratios": {
            "current_ratio": text_or_null(covered(&req.current_assets).as_ref(), 4),
            "quick_ratio": text_or_null(quick.as_ref(), 4),
            "cash_ratio": text_or_null(covered(&req.cash).as_ref(), 4),
            "credit_utilization": text_or_null(used.as_ref(), 4),
        },
        "coverage_days": text_or_null(days.as_ref(), 2),
        "cash_coverage_days": text_or_null(ratio(&quickly.times(&month), &costs).as_ref(), 2),
        "stress_test": {
            "revenue_drop_30": without(30),
            "revenue_drop_50": without(50),
            "payment_delay_60": without(60),
        },
        "recommendations": recommendations,
    })
}

pub fn coverage_from_json(payload: &Value) -> Result<Value, String> {
    Ok(analyze_liquidity(&read(payload)?))
}

/// When something is paid. The older names are read as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum MaturityBucket {
    #[serde(rename = "30_day", alias = "0-30d", alias = "30d")]
    Days30,
    #[serde(rename = "90_day", alias = "31-90d", alias = "90d")]
    Days90,
    #[serde(rename = "1_year", alias = "91-365d", alias = "1y")]
    Year,
    #[serde(rename = "over_1_year", alias = "1y+")]
    Later,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidityAsset {
    #[serde(default)]
    pub asset_id: String,
    pub value: Money,
    /// The part that is lost when it has to be sold in a hurry.
    #[serde(default)]
    pub haircut: Money,
    pub maturity_bucket: MaturityBucket,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Liability {
    #[serde(default)]
    pub liability_id: String,
    pub value: Money,
    /// The part that is asked back within 30 days in a bad month.
    pub outflow_rate: Money,
    pub maturity_bucket: MaturityBucket,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidityAnalysisRequest {
    #[serde(default)]
    pub company_id: String,
    #[serde(default)]
    pub reporting_date: String,
    #[serde(default)]
    pub liquid_assets: Vec<LiquidityAsset>,
    #[serde(default)]
    pub liabilities: Vec<Liability>,
    /// What is sure to come in within 30 days.
    pub expected_inflows: Money,
}

/// `/analyze` of the risk, by the rules of Basel III.
///
/// - the coverage ratio is what the assets bring in a hurry over what goes out in a bad month. What comes in counts for at
///   most three quarters of what goes out;
/// - the funding ratio takes 95% of the liabilities as safe, and half of the assets as in need of it;
/// - the horizon is for how many whole days the assets pay for what goes out;
/// - `maturity_mismatch` is what comes free less what has to be paid in each time;
/// - the risk is low from a coverage of 150%, medium from 100%, and high below. With nothing going out the ratio is null
///   and the risk low.
///
/// Until 2026-12-26 a tenth of all liabilities was taken to come in every month, the ratio stopped at 500, and every
/// company had the same mismatch of -50,000, -200,000 and -100,000.
pub fn analyze_liquidity_risk(req: &LiquidityAnalysisRequest) -> Value {
    let one = Money::from_i64(1);
    let total = |amounts: Vec<Money>| Money::sum(amounts.iter());
    let assets = &req.liquid_assets;
    let buffer = total(
        assets
            .iter()
            .map(|a| a.value.times(&one.minus(&a.haircut)))
            .collect(),
    );
    let gross = Money::sum(assets.iter().map(|asset| &asset.value));
    let owed = Money::sum(req.liabilities.iter().map(|debt| &debt.value));
    let goes = total(
        req.liabilities
            .iter()
            .map(|debt| debt.value.times(&debt.outflow_rate))
            .collect(),
    );

    let most = goes.times(&hundredths(75));
    let comes = if req.expected_inflows < most {
        &req.expected_inflows
    } else {
        &most
    };
    let coverage = percent(&buffer, &goes.minus(comes));
    let funding = percent(&owed.times(&hundredths(95)), &gross.times(&hundredths(50)));
    let days = ratio(&buffer.times(&Money::from_i64(30)), &goes).map(|days| days.truncate());
    let mismatch = |bucket: MaturityBucket| {
        let free = assets
            .iter()
            .filter(|asset| asset.maturity_bucket == bucket);
        let due = req
            .liabilities
            .iter()
            .filter(|debt| debt.maturity_bucket == bucket);
        let left = Money::sum(free.map(|asset| &asset.value));
        text(&left.minus(&Money::sum(due.map(|debt| &debt.value))), 2)
    };
    let reaches = |wanted: i64| {
        let wanted = Money::from_i64(wanted);
        coverage.as_ref().is_none_or(|coverage| *coverage >= wanted)
    };
    json!({
        "company_id": req.company_id,
        "reporting_date": req.reporting_date,
        "lcr_ratio": text_or_null(coverage.as_ref(), 2),
        "nsfr_ratio": text_or_null(funding.as_ref(), 2),
        "liquid_asset_buffer": text(&buffer, 2),
        "net_cash_position": text(&buffer.minus(&goes), 2),
        "maturity_mismatch": {
            "30_day": mismatch(MaturityBucket::Days30),
            "90_day": mismatch(MaturityBucket::Days90),
            "1_year": mismatch(MaturityBucket::Year),
            "over_1_year": mismatch(MaturityBucket::Later),
        },
        "survival_horizon_days": text_or_null(days.as_ref(), 0),
        "liquidity_risk_rating": if reaches(150) {
            "LOW"
        } else if reaches(100) {
            "MEDIUM"
        } else {
            "HIGH"
        },
    })
}

pub fn risk_from_json(payload: &Value) -> Result<Value, String> {
    Ok(analyze_liquidity_risk(&read(payload)?))
}
