//! The figures a treasurer looks at first.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::Money;

use crate::{percent, ratio, read};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TreasuryAnalyticsRequest {
    pub company_id: String,
    pub total_cash: Money,
    pub monthly_inflow: Money,
    pub monthly_outflow: Money,
    pub short_term_debt: Money,
    pub total_debt: Money,
    pub investments: Money,
    /// What the investments bring in a year. Without it nobody can say what they yield.
    pub investment_income: Option<Money>,
    /// Above zero when more is to be received in other currencies than has to be paid.
    pub fx_exposure: Money,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TreasuryKpi {
    pub name: String,
    /// `None`, answered as null, when it cannot be worked out.
    pub value: Option<Money>,
    pub unit: String,
    pub benchmark: Money,
    /// `good`, `warning`, `critical`, or `unknown` without a value.
    pub status: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TreasuryAnalyticsResult {
    pub company_id: String,
    pub kpis: Vec<TreasuryKpi>,
    pub cash_adequacy_days: Option<Money>,
    pub debt_service_ratio: Option<Money>,
    pub investment_yield: Option<Money>,
    pub fx_risk_score: Option<Money>,
}

/// How many places a ratio keeps.
const RATIO_PLACES: i64 = 10;

/// `/analyze` of the treasury.
///
/// - the cash lasts for as many days as it covers a month of 30 days of outflow. With nothing going out there is no such
///   number;
/// - the debt that is due soon is a part of what comes in in a month;
/// - the yield is what the investments bring in a year as a part of them;
/// - the currency score is the exposure as a part of the cash, whichever way it points, and at most 100;
/// - the last figure is how much of the money is invested.
///
/// Until 2026-12-26 the yield was always 5% and was divided by the cash, a company that owed in other currencies had no
/// risk, idle cash was always good, and a runway without an outflow was 999 days.
pub fn analyze_treasury(req: &TreasuryAnalyticsRequest) -> TreasuryAnalyticsResult {
    let short = |figure: Option<Money>| figure.map(|figure| figure.round(RATIO_PLACES));
    let hundred = Money::from_i64(100);
    let net = req.monthly_inflow.minus(&req.monthly_outflow);
    let a_month = req.total_cash.times(&Money::from_i64(30));
    let days = short(ratio(&a_month, &req.monthly_outflow));
    let debt = short(percent(&req.short_term_debt, &req.monthly_inflow));
    let earned = req.investment_income.as_ref();
    let yields = short(earned.and_then(|earned| percent(earned, &req.investments)));
    let at_risk = percent(&req.fx_exposure.abs(), &req.total_cash);
    let at_risk = short(at_risk).map(|score| if score > hundred { hundred } else { score });
    let invested = short(percent(
        &req.investments,
        &req.total_cash.plus(&req.investments),
    ));

    TreasuryAnalyticsResult {
        company_id: req.company_id.clone(),
        kpis: vec![
            kpi(
                "Net Cash Flow",
                Some(net),
                "USD",
                Wanted::Above(0, 0),
                "Monthly net cash position",
            ),
            kpi(
                "Cash Runway",
                days.clone(),
                "days",
                Wanted::Above(90, 30),
                "Days of cash available at current burn",
            ),
            kpi(
                "Debt Service Ratio",
                debt.clone(),
                "%",
                Wanted::Below(30, 50),
                "Short-term debt as % of monthly inflow",
            ),
            kpi(
                "Investment Yield",
                yields.clone(),
                "%",
                Wanted::Above(5, 0),
                "Annual income as % of investments",
            ),
            kpi(
                "FX Risk Score",
                at_risk.clone(),
                "score",
                Wanted::Below(20, 50),
                "Foreign exchange exposure risk",
            ),
            kpi(
                "Cash Utilization",
                invested,
                "%",
                Wanted::Above(70, 0),
                "Cash deployed in investments vs idle",
            ),
        ],
        cash_adequacy_days: days,
        debt_service_ratio: debt,
        investment_yield: yields,
        fx_risk_score: at_risk,
    }
}

/// The two limits of a figure: good on the right side of the first, and critical on the wrong side of the second.
enum Wanted {
    Above(i64, i64),
    Below(i64, i64),
}

fn kpi(
    name: &str,
    value: Option<Money>,
    unit: &str,
    wanted: Wanted,
    description: &str,
) -> TreasuryKpi {
    let whole = Money::from_i64;
    let word = |good: bool, warning: bool| match (good, warning) {
        (true, _) => "good",
        (false, true) => "warning",
        (false, false) => "critical",
    };
    let (benchmark, status) = match (&wanted, &value) {
        (Wanted::Above(good, _) | Wanted::Below(good, _), None) => (*good, "unknown"),
        (Wanted::Above(good, 0), Some(value)) => (*good, word(*value > whole(*good), true)),
        (Wanted::Above(good, least), Some(value)) => {
            (*good, word(*value > whole(*good), *value > whole(*least)))
        }
        (Wanted::Below(good, most), Some(value)) => {
            (*good, word(*value < whole(*good), *value < whole(*most)))
        }
    };
    TreasuryKpi {
        name: name.to_string(),
        value,
        unit: unit.to_string(),
        benchmark: whole(benchmark),
        status: status.to_string(),
        description: description.to_string(),
    }
}

pub fn from_json(payload: &Value) -> Result<Value, String> {
    serde_json::to_value(analyze_treasury(&read(payload)?)).map_err(|error| error.to_string())
}
