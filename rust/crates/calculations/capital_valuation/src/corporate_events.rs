//! Buying a company: how the price is paid, how the joining goes, and what it brings. A sale is in
//! `vimbai_group_accounting::divestiture`.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::figures::{
    above_zero, as_sent, from_zero_to, hundredths, not_below_zero, percent, ratio, read, text,
    text_or_null,
};
use vimbai_common::Money;
use vimbai_market_risk::growth::{e_to, logarithm};

use crate::irr::rate_of;
use crate::time_value::{grown, growth, periods, MOST_PERIODS};

#[derive(Debug, Clone, Deserialize)]
struct DealRequest {
    deal_id: String,
    #[serde(default)]
    deal_date: String,
    total_value: Money,
    #[serde(default)]
    seller_preference: String,
    #[serde(default)]
    tax_efficiency_priority: bool,
    #[serde(default)]
    earnout_required: bool,
    escrow_percentage: Option<Money>,
}

/// Three ways to pay for a company, and the one the seller prefers.
///
/// - all of it now, eight tenths now and two later by results, or six tenths now, two later and two by results. The parts come to the
///   price, to the cent. What is held back until the promises are checked is a tenth, a twentieth or eight hundredths;
/// - the marks for tax, speed and risk, and who bears which risk, are fixed. They are the same for every deal and are no advice on tax.
pub fn deal_from_json(payload: &Value) -> Result<Value, String> {
    let request: DealRequest = read(payload)?;
    let price = &request.total_value;
    above_zero(price, "total_value")?;
    if let Some(escrow) = &request.escrow_percentage {
        from_zero_to(escrow, 1, "escrow_percentage")?;
    }
    let way = |name: &str, parts: [i64; 3], held: i64, marks: [i64; 3]| {
        let paid = price.allocate(&parts.map(Money::from_i64), 2);
        let mark = |at: usize| text(&hundredths(marks[at]), 2);
        json!({
            "structure_type": name,
            "upfront_payment": text(&paid[0], 2),
            "deferred_payment": text(&paid[1], 2),
            "earnout": text(&paid[2], 2),
            "escrow": text(&price.times(&hundredths(held)), 2),
            "tax_efficiency": mark(0),
            "speed_close": mark(1),
            "risk_transfer": mark(2),
        })
    };
    let options = [
        way("All Cash", [100, 0, 0], 10, [70, 90, 80]),
        way("Share Exchange", [80, 0, 20], 5, [90, 50, 60]),
        way("Hybrid (Cash + Stock)", [60, 20, 20], 8, [85, 70, 70]),
    ];
    let recommended = match request.seller_preference.as_str() {
        "cash" => &options[0],
        "stock" => &options[1],
        _ => &options[2],
    };
    let for_tax = if request.tax_efficiency_priority {
        "Hybrid"
    } else if request.seller_preference == "stock" {
        "Share"
    } else {
        "Cash"
    };
    let mut recommendations = Vec::new();
    if request.tax_efficiency_priority {
        recommendations.push("Consider share exchange to optimize seller tax position");
    }
    if request.earnout_required {
        recommendations.push("Structure earnout with clear KPIs and caps");
    }
    if request
        .escrow_percentage
        .as_ref()
        .is_some_and(|held| *held < hundredths(10))
    {
        recommendations.push("Consider higher escrow for warranty protection");
    }
    Ok(json!({
        "deal_id": request.deal_id,
        "deal_date": request.deal_date,
        "structure_options": options,
        "recommended_structure": recommended,
        "tax_considerations": {
            "asset_deal": { "capital_gains_exposure": "High", "step_up_benefit": true, "liability_assumption": true },
            "share_deal": { "capital_gains_exposure": "Medium", "step_up_benefit": false, "liability_assumption": false },
            "recommended": for_tax,
        },
        "risk_allocation": {
            "completion_risk": { "buyer": "0.70", "seller": "0.30" },
            "earnout_risk": { "buyer": "0.50", "seller": "0.50" },
            "warranty_risk": { "buyer": "0.30", "seller": "0.70" },
        },
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Milestone {
    status: String,
    #[serde(default)]
    completion_percentage: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct JoiningRequest {
    deal_id: String,
    #[serde(default)]
    status_date: String,
    synergies_achieved: Money,
    synergies_target: Money,
    integration_costs_actual: Money,
    integration_costs_budget: Money,
    #[serde(default)]
    days_since_close: Money,
    #[serde(default)]
    milestones: Vec<Milestone>,
}

/// How the joining of two companies goes, against its plan.
///
/// - the gains are `On Track` from nine tenths of the target, `Behind` from seven tenths, and `Critical` below. Without a target
///   there is no mark;
/// - three things are a risk: gains below eight tenths of the target, costs more than a tenth above the budget, and more than three
///   tenths of the milestones late. None is `Green`, one `Amber`, and more `Red`.
pub fn joining_from_json(payload: &Value) -> Result<Value, String> {
    let request: JoiningRequest = read(payload)?;
    let (gained, aimed) = (&request.synergies_achieved, &request.synergies_target);
    let (cost, budget) = (
        &request.integration_costs_actual,
        &request.integration_costs_budget,
    );
    not_below_zero(aimed, "synergies_target")?;
    not_below_zero(budget, "integration_costs_budget")?;
    not_below_zero(&request.days_since_close, "days_since_close")?;
    for milestone in &request.milestones {
        from_zero_to(
            &milestone.completion_percentage,
            100,
            "completion_percentage",
        )?;
    }
    let rate = percent(gained, aimed);
    let at_least = |hundredths: i64| {
        rate.as_ref()
            .map(|rate| *rate >= Money::from_i64(hundredths))
    };
    let on_track = at_least(90);
    let status = at_least(70).map(|behind| match (on_track, behind) {
        (Some(true), _) => "On Track",
        (_, true) => "Behind",
        _ => "Critical",
    });
    let over = cost.minus(budget);
    let count = |status: &str| {
        request
            .milestones
            .iter()
            .filter(|one| one.status == status)
            .count()
    };
    let (all, delayed) = (request.milestones.len(), count("Delayed"));
    let done = Money::sum(
        request
            .milestones
            .iter()
            .map(|one| &one.completion_percentage),
    );

    let mut risks = Vec::new();
    if at_least(80) == Some(false) {
        risks.push("Synergy realization behind schedule");
    }
    if over > budget.times(&hundredths(10)) {
        risks.push("Integration costs exceeding budget");
    }
    if delayed * 10 > all * 3 {
        risks.push("Multiple milestone delays");
    }
    let mut recommendations = Vec::new();
    if on_track == Some(false) {
        recommendations.push("Accelerate synergy capture - consider additional resources");
    }
    if delayed > 2 {
        recommendations.push("Review delayed milestones and reallocate resources");
    }
    if over > Money::zero() {
        recommendations.push("Cost overrun requires immediate attention - review scope");
    }
    Ok(json!({
        "deal_id": request.deal_id,
        "status_date": request.status_date,
        "synergy_performance": {
            "target": as_sent(aimed),
            "achieved": as_sent(gained),
            "rate": text_or_null(rate.as_ref(), 2),
            "variance": text(&gained.minus(aimed), 2),
            "status": status,
            "daily_rate": text_or_null(ratio(gained, &request.days_since_close).as_ref(), 2),
        },
        "cost_performance": {
            "budget": as_sent(budget),
            "actual": as_sent(cost),
            "variance": text(&over, 2),
            "variance_percentage": text_or_null(percent(&over, budget).as_ref(), 2),
            "status": if over > Money::zero() { "Over Budget" } else { "Under Budget" },
        },
        "integration_progress": {
            "total_milestones": all,
            "completed": count("Completed"),
            "in_progress": count("In Progress"),
            "delayed": delayed,
            "average_completion": text_or_null(ratio(&done, &Money::from_u64(all as u64)).as_ref(), 2),
            "days_since_close": request.days_since_close.to_fixed(0),
        },
        "risk_areas": risks,
        "overall_status": match risks.len() {
            0 => "Green",
            1 => "Amber",
            _ => "Red",
        },
        "recommendations": recommendations,
    }))
}

#[derive(Debug, Clone, Deserialize)]
struct Gain {
    category: String,
    annual_value: Money,
    probability: Money,
    #[serde(default)]
    timing_months: Money,
}

#[derive(Debug, Clone, Deserialize)]
struct GainsRequest {
    deal_id: String,
    #[serde(default)]
    synergies: Vec<Gain>,
    integration_costs: Money,
    cost_of_capital: Money,
}

/// What 1 becomes in so many months at a rate for a year.
fn over_months(rate: &Money, months: &Money) -> Result<Money, String> {
    let years = months.over(&Money::from_i64(12));
    if years.truncate() == years {
        return grown(rate, periods(&years, "timing_months")?);
    }
    let by = logarithm(&growth(rate)?, 30)?;
    e_to(&by.times(months).over(&Money::from_i64(12)).round(30), 30)
}

/// The rate for a year at which the gains, each in its month, are worth the costs, which come now.
fn yearly_return(cost: &Money, gains: &[(Money, u32)]) -> Result<Money, String> {
    let last = gains.iter().map(|(_, month)| *month).max().unwrap_or(0) as usize;
    let mut flows = vec![Money::zero(); last + 1];
    for (amount, month) in gains {
        let flow = &mut flows[*month as usize];
        *flow = flow.plus(amount);
    }
    let monthly = rate_of(&cost.minus(&flows[0]), &flows[1..])?;
    Ok(grown(&monthly, 12)?.minus(&Money::from_i64(1)))
}

/// What the gains of joining two companies are worth, against what the joining costs.
///
/// - every gain counts for as much of it as is likely, and is worth less the later it comes. It counts for one year, although a gain
///   can come back every year;
/// - the costs are taken a tenth higher than planned, and `risk_adjusted_value` is three quarters of the worth;
/// - `irr` is the rate for a year at which the gains are worth the costs, each in its month. When the gains of the first day already
///   pay for it, or never do, there is none. `three_year_growth` is by how much the money would have to grow each year for three
///   years to get from the costs to the worth. Until 2026-12-26 that figure was called `irr`.
pub fn gains_from_json(payload: &Value) -> Result<Value, String> {
    let request: GainsRequest = read(payload)?;
    not_below_zero(&request.integration_costs, "integration_costs")?;
    let [mut revenue, mut cost, mut operational, mut other] = [(); 4].map(|()| Money::zero());
    let mut worth = Money::zero();
    let mut dated = Some(Vec::new());
    for gain in &request.synergies {
        from_zero_to(&gain.probability, 1, "probability")?;
        not_below_zero(&gain.timing_months, "timing_months")?;
        if gain.timing_months > Money::from_u64(u64::from(MOST_PERIODS)) {
            return Err(format!("timing_months can be {MOST_PERIODS} at most"));
        }
        let likely = gain.annual_value.times(&gain.probability);
        let kind = match gain.category.as_str() {
            "revenue" => &mut revenue,
            "cost" => &mut cost,
            "operational" => &mut operational,
            _ => &mut other,
        };
        *kind = kind.plus(&likely);
        worth =
            worth.plus(&likely.over(&over_months(&request.cost_of_capital, &gain.timing_months)?));
        match periods(&gain.timing_months, "timing_months") {
            Ok(month) => dated
                .iter_mut()
                .for_each(|dated| dated.push((likely.clone(), month))),
            Err(_) => dated = None,
        }
    }
    let yearly = Money::sum([&revenue, &cost, &operational, &other]);
    let costs = request.integration_costs.times(&hundredths(110));
    let net = worth.minus(&costs);
    let payback =
        ratio(&costs.times(&Money::from_i64(12)), &yearly).filter(|months| !months.is_negative());
    let hundred = |rate: Money| rate.times(&Money::from_i64(100));
    let irr = dated
        .and_then(|dated| yearly_return(&costs, &dated).ok())
        .map(hundred);
    let grows = ratio(&worth, &costs).filter(|times| *times > Money::zero());
    let grows = match grows {
        Some(times) => {
            let third = logarithm(&times.round(30), 30)?.over(&Money::from_i64(3));
            Some(hundred(
                e_to(&third.round(30), 30)?.minus(&Money::from_i64(1)),
            ))
        }
        None => None,
    };

    let fifth = hundredths(20);
    let mut recommendations = Vec::new();
    if yearly < request.integration_costs.times(&fifth) {
        recommendations.push("Synergy case appears weak relative to integration costs");
    }
    if payback
        .as_ref()
        .is_some_and(|months| *months > Money::from_i64(36))
    {
        recommendations.push("Long payback period - ensure board alignment on timeline");
    }
    if revenue < yearly.times(&fifth) {
        recommendations.push("Limited revenue synergies - ensure cost synergies are achievable");
    }
    if net.is_negative() {
        recommendations.push("WARNING: Negative net synergy value - reconsider deal economics");
    }
    Ok(json!({
        "deal_id": request.deal_id,
        "synergy_summary": {
            "revenue_synergies": text(&revenue, 2),
            "cost_synergies": text(&cost, 2),
            "operational_synergies": text(&operational, 2),
            "other_synergies": text(&other, 2),
            "total_annual_synergies": text(&yearly, 2),
        },
        "pv_synergies": text(&worth, 2),
        "pv_integration_costs": text(&costs, 2),
        "net_synergy_value": text(&net, 2),
        "irr": text_or_null(irr.as_ref(), 2),
        "three_year_growth": text_or_null(grows.as_ref(), 2),
        "payback_months": text_or_null(payback.as_ref(), 2),
        "risk_adjusted_value": text(&worth.times(&hundredths(75)), 2),
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal(changes: Value) -> Value {
        let mut asked = json!({ "deal_id": "D1", "deal_date": "2026-11-03", "total_value": 1000 });
        for (name, value) in changes.as_object().unwrap() {
            asked[name] = value.clone();
        }
        deal_from_json(&asked).unwrap()
    }

    #[test]
    fn three_ways_to_pay() {
        let out = deal(
            json!({ "seller_preference": "stock", "escrow_percentage": 0.05, "earnout_required": true }),
        );
        let row = |at: usize| {
            ["upfront_payment", "deferred_payment", "earnout", "escrow"].map(|name| {
                out["structure_options"][at][name]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
        };
        assert_eq!(row(0), ["1000.00", "0.00", "0.00", "100.00"]);
        assert_eq!(row(1), ["800.00", "0.00", "200.00", "50.00"]);
        assert_eq!(row(2), ["600.00", "200.00", "200.00", "80.00"]);
        assert_eq!(out["recommended_structure"], out["structure_options"][1]);
        assert_eq!(out["tax_considerations"]["recommended"], "Share");
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);
        assert_eq!(out["deal_date"], "2026-11-03");
    }

    #[test]
    fn the_seller_and_the_tax_choose() {
        assert_eq!(
            deal(json!({ "seller_preference": "cash" }))["recommended_structure"]["structure_type"],
            "All Cash"
        );
        assert_eq!(
            deal(json!({}))["recommended_structure"]["structure_type"],
            "Hybrid (Cash + Stock)"
        );
        assert_eq!(deal(json!({}))["recommendations"], json!([]));
        assert_eq!(
            deal(json!({ "tax_efficiency_priority": true }))["tax_considerations"]["recommended"],
            "Hybrid"
        );
    }

    #[test]
    fn the_parts_come_to_the_price() {
        let out = deal(json!({ "total_value": "0.03" }));
        let hybrid = &out["structure_options"][2];
        let parts = ["upfront_payment", "deferred_payment", "earnout"]
            .map(|name| Money::parse(hybrid[name].as_str().unwrap()).unwrap());
        assert_eq!(Money::sum(&parts).to_fixed(2), "0.03");
    }

    fn joining() -> Value {
        json!({ "deal_id": "D1", "status_date": "2026-11-03", "synergies_achieved": 75, "synergies_target": 100,
                "integration_costs_actual": 55, "integration_costs_budget": 40, "days_since_close": 45,
                "milestones": [{ "status": "Completed", "completion_percentage": 100 }, { "status": "In Progress", "completion_percentage": 50 },
                               { "status": "Delayed", "completion_percentage": 20 }, { "status": "Delayed", "completion_percentage": 10 }] })
    }

    #[test]
    fn a_joining_that_runs_late_and_over_budget() {
        let out = joining_from_json(&joining()).unwrap();
        assert_eq!(
            out["synergy_performance"],
            json!({ "target": "100.00", "achieved": "75.00", "rate": "75.00", "variance": "-25.00", "status": "Behind", "daily_rate": "1.67" })
        );
        assert_eq!(out["cost_performance"]["variance_percentage"], "37.50");
        assert_eq!(out["cost_performance"]["status"], "Over Budget");
        assert_eq!(out["integration_progress"]["average_completion"], "45.00");
        assert_eq!(out["risk_areas"].as_array().unwrap().len(), 3);
        assert_eq!(out["overall_status"], "Red");
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_joining_that_goes_well_and_one_without_a_plan() {
        let mut well = joining();
        well["synergies_achieved"] = json!(90);
        well["integration_costs_actual"] = json!(44);
        well["milestones"] = json!([]);
        let out = joining_from_json(&well).unwrap();
        assert_eq!(
            (
                &out["overall_status"],
                &out["synergy_performance"]["status"]
            ),
            (&json!("Green"), &json!("On Track"))
        );
        assert!(out["integration_progress"]["average_completion"].is_null());
        for name in [
            "synergies_target",
            "integration_costs_budget",
            "integration_costs_actual",
            "days_since_close",
        ] {
            well[name] = json!(0);
        }
        let out = joining_from_json(&well).unwrap();
        assert!(
            out["synergy_performance"]["rate"].is_null()
                && out["synergy_performance"]["status"].is_null()
        );
        assert!(
            out["synergy_performance"]["daily_rate"].is_null()
                && out["cost_performance"]["variance_percentage"].is_null()
        );
        assert_eq!(out["overall_status"], "Green");
    }

    fn gains(rows: &[(&str, i64, &str, &str)], costs: i64, rate: &str) -> Value {
        let rows: Vec<Value> = rows
            .iter()
            .map(|(kind, value, likely, months)| json!({ "category": kind, "annual_value": value, "probability": likely, "timing_months": months }))
            .collect();
        gains_from_json(&json!({ "deal_id": "D1", "synergies": rows, "integration_costs": costs, "cost_of_capital": rate })).unwrap()
    }

    #[test]
    fn what_the_gains_are_worth() {
        let rows = [
            ("revenue", 120, "0.6", "12"),
            ("cost", 200, "0.8", "6"),
            ("operational", 50, "0.5", "24"),
            ("staff", 30, "1", "0"),
        ];
        let out = gains(&rows, 150, "0.09");
        assert_eq!(
            out["synergy_summary"],
            json!({ "revenue_synergies": "72.00", "cost_synergies": "160.00", "operational_synergies": "25.00",
                    "other_synergies": "30.00", "total_annual_synergies": "287.00" })
        );
        assert_eq!(out["pv_synergies"], "270.35");
        assert_eq!(out["pv_integration_costs"], "165.00");
        assert_eq!(out["net_synergy_value"], "105.35");
        assert_eq!(out["three_year_growth"], "17.89");
        assert_eq!(out["payback_months"], "6.90");
        assert_eq!(out["risk_adjusted_value"], "202.76");
        assert_eq!(out["recommendations"], json!([]));
    }

    #[test]
    fn the_return_is_the_rate_that_makes_both_sides_equal() {
        // 110 now and 133.1 after two years
        assert_eq!(
            gains(&[("revenue", 1331, "0.1", "24")], 100, "0.09")["irr"],
            "10.00"
        );
        assert!(gains(&[("revenue", 1331, "0.1", "24.5")], 100, "0.09")["irr"].is_null());
        assert!(gains(&[("revenue", 200, "1", "0")], 100, "0.09")["irr"].is_null());
        assert!(gains(&[], 100, "0.09")["irr"].is_null());
    }

    #[test]
    fn a_weak_case_is_said_to_be_one() {
        let out = gains(&[("cost", 10, "1", "12")], 1000, "0.1");
        assert_eq!(out["recommendations"].as_array().unwrap().len(), 4);
        let none = gains(&[], 0, "0.1");
        assert!(none["payback_months"].is_null() && none["three_year_growth"].is_null());
        let wrong = json!({ "deal_id": "D", "integration_costs": 1, "cost_of_capital": 0, "synergies": [{ "category": "cost", "annual_value": 1 }] });
        assert!(gains_from_json(&wrong).unwrap_err().contains("probability"));
    }
}
