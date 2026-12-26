//! Figures captured from the six Python services on canonical inputs, now exact.

use serde_json::{json, Value};
use vimbai_common::Money;

use crate::{credit, distress, fraud, millionths, options, regulatory, var};

#[test]
fn an_option_portfolio_adds_up() {
    let asked = json!({"company_id": "co", "options": [
        {"strike_price": 100, "spot_price": 100, "time_to_expiry": 1, "volatility": 0.2,
         "risk_free_rate": 0.05, "notional": 1000},
        {"option_type": "put", "strike_price": 90, "spot_price": 100, "time_to_expiry": 0.5,
         "volatility": 0.25, "risk_free_rate": 0.05, "notional": 500}
    ]});
    let out = options::pricing_from_json(&asked).unwrap();
    let first = &out["option_valuations"][0];
    assert_eq!(first["premium"], "10.4506");
    assert_eq!(first["delta"], "0.6368");
    assert_eq!(first["gamma"], "0.018762");
    assert_eq!(first["vega"], "0.3752");
    assert_eq!(first["moneyness"], "ATM");
    let second = &out["option_valuations"][1];
    assert_eq!(second["premium"], "2.2150");
    assert_eq!(second["delta"], "-0.2045");
    assert_eq!(second["moneyness"], "OTM");
    assert_eq!(out["portfolio_summary"]["total_premium"], "11558.09");
    assert_eq!(out["portfolio_summary"]["avg_premium_pct"], "7.7054");
    assert_eq!(out["greeks_summary"]["delta"], "534.6039");
    assert_eq!(out["greeks_summary"]["gamma"], "26.785552");
    assert_eq!(out["greeks_summary"]["vega"], "475.5345");
    let advice = json!(["Gamma risk elevated - monitor position closely"]);
    assert_eq!(out["recommendations"], advice);
}

#[test]
fn a_day_of_waiting_costs_what_the_textbook_says() {
    let theta = |kind: &str| {
        let asked = json!({"company_id": "co", "options": [{"option_type": kind, "strike_price": 100,
            "spot_price": 100, "time_to_expiry": 1, "volatility": 0.2, "risk_free_rate": 0.05}]});
        options::pricing_from_json(&asked).unwrap()["option_valuations"][0]["theta"].clone()
    };
    // the service gave -0.0186 and -0.0151
    assert_eq!(theta("call"), "-0.0176");
    assert_eq!(theta("put"), "-0.0045");
}

#[test]
fn an_option_in_the_money_shows_what_it_is_worth_today() {
    let asked = json!({"company_id": "co", "options": [{"strike_price": 80, "spot_price": 100,
        "time_to_expiry": 1, "volatility": 0.2, "risk_free_rate": 0.05}]});
    let out = options::pricing_from_json(&asked).unwrap();
    let valued = &out["option_valuations"][0];
    assert_eq!(valued["moneyness"], "ITM");
    assert_eq!(valued["intrinsic_value"], "20.00");
    let figure = |name: &str| Money::from_json(&valued[name]).unwrap();
    let time_value = figure("premium").minus(&figure("intrinsic_value"));
    assert_eq!(figure("time_value"), time_value);
    assert!(time_value > Money::zero());
}

#[test]
fn an_option_that_cannot_be_priced_is_refused_by_number_and_name() {
    let asked = json!({"company_id": "co", "options": [{"strike_price": 80, "spot_price": 100,
        "time_to_expiry": 0, "volatility": 0.2, "risk_free_rate": 0.05}]});
    let refused = options::pricing_from_json(&asked).unwrap_err();
    assert!(refused.contains("option 1") && refused.contains("time_to_expiry"));
}

#[test]
fn value_at_risk_uses_the_correlation() {
    let out = var::calculate_from_json(&json!({
        "company_id": "co", "portfolio_name": "Book", "holding_period_days": 10, "positions": [
            {"instrument": "equity", "exposure": 1000000, "volatility": 0.2},
            {"instrument": "bond", "exposure": 500000, "volatility": 0.08, "correlation": 0.3}
        ]
    }))
    .unwrap();
    assert_eq!(out["total_exposure"], "1500000.00");
    // the root of (200,000 + 0.3 x 40,000)^2 + (1 - 0.3^2) x 40,000^2, from Python
    assert_eq!(out["portfolio_volatility"], "0.1436");
    assert_eq!(out["var_95"], "1120533.62");
    assert_eq!(out["var_99"], "1584414.11");
    assert_eq!(out["expected_shortfall"], "1405264.96");
    assert_eq!(out["stress_loss_2sd"], "430813.18");
    assert_eq!(out["stress_loss_3sd"], "646219.78");
    assert_eq!(out["risk_level"], "high");
}

#[test]
fn an_empty_portfolio_has_no_risk_and_a_long_exposure_keeps_its_digits() {
    let out = var::calculate_from_json(&json!({"company_id": "co"})).unwrap();
    assert_eq!(out["total_exposure"], "0.00");
    assert_eq!(out["var_95"], "0.00");
    assert_eq!(out["risk_level"], "low");
    let long = json!({"company_id": "co", "positions": [
        {"exposure": "100000000000000000000.10", "volatility": "0.10"}
    ]});
    let out = var::calculate_from_json(&long).unwrap();
    assert_eq!(out["total_exposure"], "100000000000000000000.10");
    assert_eq!(out["stress_loss_2sd"], "20000000000000000000.02");
    let beyond = json!({"company_id": "co", "positions": [{"exposure": 1, "correlation": 1.2}]});
    assert!(var::calculate_from_json(&beyond)
        .unwrap_err()
        .contains("correlation"));
    let backwards = json!({"company_id": "co", "holding_period_days": -1});
    assert!(var::calculate_from_json(&backwards).is_err());
}

#[test]
fn distress_prediction_matches_the_service() {
    let out = distress::predict_from_json(&json!({"company": {
        "company_id": "co", "industry": "manufacturing", "total_assets": 1000000,
        "working_capital": 200000, "retained_earnings": 150000, "ebit": 120000,
        "total_equity": 400000, "total_liabilities": 600000, "revenue": 1500000
    }}))
    .unwrap();
    for (name, expected) in [
        ("z1", "0.24"),
        ("z2", "0.21"),
        ("z3", "0.40"),
        ("z4", "0.40"),
        ("z5", "1.50"),
        ("z_score", "2.75"),
        ("zone", "GREY"),
        ("probability_distress", "0.35"),
        ("years_to_distress", "2.5"),
    ] {
        assert_eq!(out[name], expected, "{name}");
    }
}

#[test]
fn the_manufacturing_threshold_differs_from_the_general_one() {
    // z = 2.7: SAFE for a trading company, GREY for a manufacturer
    for (industry, zone) in [("manufacturing", "GREY"), ("retail", "SAFE")] {
        let asked = json!({"company": {"company_id": "co", "industry": industry,
            "total_assets": 1000000, "revenue": 2700000}});
        assert_eq!(distress::predict_from_json(&asked).unwrap()["zone"], zone);
    }
}

fn borrower(kind: &str, financials: Value) -> Value {
    json!({
        "borrower": {"borrower_id": "b1", "facility_type": kind, "total_exposure": 1000000,
            "collateral_value": 400000, "guarantee_value": 100000},
        "financials": financials, "margin": 0.08
    })
}

#[test]
fn credit_risk_matches_the_service() {
    let strong = json!({"debt_to_equity": 0.8, "interest_coverage": 6, "current_ratio": 2.5,
        "free_cash_flow": 300000});
    let out = credit::analyze_from_json(&borrower("term_loan", strong)).unwrap();
    // financial 100 x 0.7 + qualitative 50 x 0.3 = 85: without good soft factors it is no AAA
    assert_eq!(out["credit_rating"], "AA");
    assert_eq!(out["rating_grade"], 2);
    assert_eq!(out["recommendation"], "APPROVE");
    assert_eq!(out["covenants_required"], json!([]));
    assert_eq!(out["lgd_calculations"]["recovery_rate"], "0.5000");
    assert_eq!(out["ead_calculations"]["exposure_at_default"], "1000000.00");
    // 0.0005 x 0.5 x 1,000,000
    assert_eq!(out["total_expected_loss"], "250.00");
    assert_eq!(out["risk_adjusted_return"], "7.9750");
    let pd = &out["pd_calculations"];
    assert_eq!(pd["five_year_pd"], "0.0024975012");
    assert_eq!(pd["lifetime_pd"], "0.0005000000");
}

#[test]
fn a_weak_borrower_is_declined_with_covenants() {
    let out = credit::analyze_from_json(&json!({
        "borrower": {"borrower_id": "b2", "facility_type": "revolving", "total_exposure": 500000,
            "current_exposure": 400000, "undrawn_committed": 200000},
        "financials": {"debt_to_equity": 4, "interest_coverage": 1, "current_ratio": 0.8,
            "free_cash_flow": -50000},
        "qualitative": {"industry_outlook": "negative", "management_quality": "poor",
            "market_position": "weak"},
        "credit_period_days": 730
    }))
    .unwrap();
    assert_eq!(out["credit_rating"], "CCC");
    assert_eq!(out["recommendation"], "DECLINE");
    assert_eq!(out["risk_adjusted_return"], Value::Null);
    assert_eq!(out["covenants_required"].as_array().unwrap().len(), 5);
    assert_eq!(out["lgd_calculations"]["recovery_rate"], "0.0000");
    // three quarters of what is not drawn yet
    assert_eq!(out["ead_calculations"]["exposure_at_default"], "550000.00");
    // two years: 1 - 0.85 x 0.85
    assert_eq!(out["pd_calculations"]["lifetime_pd"], "0.2775000000");
}

#[test]
fn rating_bands_and_financial_score_match_the_service() {
    let rated = |tenths: i64| credit::rate(&Money::from_i64(tenths).over(&Money::from_i64(10))).0;
    assert_eq!(rated(900), "AAA");
    assert_eq!(rated(899), "AA");
    assert_eq!(rated(500), "BB");
    assert_eq!(rated(0), "CCC");
    let score = |figures: [&str; 4]| {
        let [debt, coverage, current, cash] = figures.map(|text| Money::parse(text).unwrap());
        let financials = credit::Financials {
            debt_to_equity: debt,
            interest_coverage: coverage,
            current_ratio: current,
            free_cash_flow: cash,
        };
        credit::financial_score(&financials, &Money::from_i64(1_000_000))
    };
    assert_eq!(score(["0.5", "10", "3", "500000"]), 100);
    assert_eq!(score(["5", "1", "0.5", "-1"]), 5);
    // free cash flow is held against 20% of the total exposure, not of what is drawn
    assert_eq!(score(["0.5", "10", "3", "150000"]), 90);
}

#[test]
fn historical_pd_uses_the_level_that_was_asked_for() {
    let asked = |defaults: i64, observations: i64, level: Value| {
        credit::historical_pd_from_json(&json!({"number_defaults": defaults,
            "total_observations": observations, "confidence_level": level}))
    };
    let out = asked(20, 1000, json!(0.95)).unwrap();
    assert_eq!(out["historical_pd"], "0.020000");
    assert_eq!(out["lower_bound"], "0.011323");
    assert_eq!(out["adjusted_pd_for_conservatism"], "0.022000");
    // 1.645 deviations, and no longer 2.58
    let out = asked(20, 1000, json!("0.90")).unwrap();
    assert_eq!(out["lower_bound"], "0.012717");
    assert_eq!(asked(0, 0, json!(0.95)).unwrap()["upper_bound"], "0.000000");
    assert!(asked(20, 1000, json!(0.8))
        .unwrap_err()
        .contains("confidence_level"));
    assert!(asked(20, 10, json!(0.95)).is_err());
}

#[test]
fn fraud_risk_matches_the_service() {
    let out = fraud::assess_from_json(&json!({
        "audit_id": "a1", "company_id": "co", "company_size": "small", "prior_fraud_history": true,
        "management_characteristics": ["high_turnover", "aggressive_targets"],
        "internal_control_gaps": ["segregation_of_duties", "a", "b", "c"]
    }))
    .unwrap();
    // (0.75 x 0.4 + 0.65 x 0.4 + 0.2 x 0.2) x 100
    assert_eq!(out["fraud_risk_score"], "60.00");
    assert_eq!(out["risk_category"], "medium");
    let areas = json!([
        "Revenue recognition",
        "Management override",
        "Financial position manipulation"
    ]);
    assert_eq!(out["high_risk_areas"], areas);
    let conclusion = "Fraud risk assessed as medium with score of 60.00";
    assert_eq!(out["conclusion"], conclusion);
    let weights = out["pressure_indicators"].as_array().unwrap();
    let weights: Vec<_> = weights.iter().map(|row| &row["weight"]).collect();
    assert_eq!(weights, ["0.30", "0.20", "0.25"]);
}

#[test]
fn a_clean_audit_reports_the_reassuring_lines_instead_of_nothing() {
    // the financial indicators are accepted and ignored, so the score stays zero
    let out = fraud::assess_from_json(&json!({"company_id": "co",
        "financial_indicators": {"revenue_decline": -0.9}}))
    .unwrap();
    assert_eq!(out["fraud_risk_score"], "0.00");
    assert_eq!(out["risk_category"], "low");
    assert_eq!(
        out["pressure_indicators"][0]["indicator"],
        "No significant pressures identified"
    );
    let areas = json!(["No high risk areas identified"]);
    assert_eq!(out["high_risk_areas"], areas);
}

fn bank(cet1: i64, tier1: i64, total: i64, liquid: i64) -> Value {
    regulatory::calculate_from_json(&json!({
        "company_id": "co", "regulator_type": "bank", "tier1_capital": tier1, "cet1_capital": cet1,
        "total_capital": total, "risk_weighted_assets": 10000000, "total_assets": 20000000,
        "liquid_assets": liquid, "net_loan": 2500000
    }))
    .unwrap()
}

#[test]
fn regulatory_ratios_match_the_service() {
    let out = bank(800_000, 900_000, 1_100_000, 3_000_000);
    let capital = |place: usize| &out["capital_ratios"][place]["actual_value"];
    assert_eq!(
        [capital(0), capital(1), capital(2)],
        ["0.0800", "0.0900", "0.1100"]
    );
    assert_eq!(out["leverage_ratios"][0]["actual_value"], "0.0450");
    assert_eq!(out["liquidity_ratios"][0]["actual_value"], "1.20");
    assert_eq!(out["overall_compliance"], "compliant");
}

#[test]
fn a_shortfall_flags_non_compliance_and_prompts_action() {
    let out = bank(250_000, 300_000, 350_000, 500_000);
    assert_eq!(out["overall_compliance"], "non_compliant");
    assert_eq!(out["capital_ratios"][0]["compliant"], false);
    assert_eq!(out["capital_ratios"][0]["buffer"], "-0.0200");
    assert_eq!(out["recommendations"].as_array().unwrap().len(), 3);
}

#[test]
fn a_figure_that_cannot_be_read_is_refused() {
    let asked = json!({"company_id": "co", "positions": [{"exposure": "1O0"}]});
    assert!(var::calculate_from_json(&asked).is_err());
    assert_eq!(millionths(150_000).to_fixed(2), "0.15");
}
