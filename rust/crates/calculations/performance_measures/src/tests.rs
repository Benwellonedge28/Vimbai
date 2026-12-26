//! Parity figures captured from the six Python services on canonical inputs.

use vimbai_common::Money;

use crate::controls::{test as test_controls, Control, DeficiencyLevel, TestingRequest};
use crate::fx::{convert, hedge, rate_of, ConversionRequest, HedgeRequest};
use crate::inventory::{
    calculate as value, PurchaseRecord, SaleRecord, ValuationMethod, ValuationRequest,
};
use crate::profit::{
    average_accounting_profit, average_profit, calculate as profit, from_cash_flow,
};
use crate::realizable::{net_realizable_value, residual_value, scrap_value};
use crate::scorecard::{score, Kpi, ScorecardRequest};

fn m(text: &str) -> Money {
    Money::parse(text).expect("an amount")
}

#[test]
fn scorecard_matches_the_service_including_its_scale_error() {
    let request = ScorecardRequest::new(
        "co",
        "2026-Q1",
        vec![
            Kpi::new("Revenue growth", "financial", m("1000000"), m("800000")).weighted(m("2")),
            Kpi::new("Margin", "financial", m("20"), m("25")),
            Kpi::new("NPS", "customer", m("50"), m("30")),
            Kpi::new("Cycle time", "internal", m("10"), m("9")),
            Kpi::new("Training hours", "learning_growth", m("0"), m("5")),
        ],
    );
    let result = score(&request);
    // perspective scores are percentages multiplied by 100 again
    assert_eq!(result.financial_score, m("8666.7"));
    assert_eq!(result.customer_score, m("6000"));
    assert_eq!(result.internal_score, m("9000"));
    assert_eq!(result.learning_score, m("10000"));
    assert_eq!(result.overall_score, m("8416.7"));
    assert_eq!(
        result.action_items[0],
        "Excellent performance across all perspectives"
    );
    assert_eq!(
        result.action_items[1],
        "NPS: Below target (60%) - review strategy"
    );
    assert_eq!(
        result.perspectives["financial"]["kpis"][0]["achievement_pct"],
        "80.0"
    );
    // beating a target earns no extra credit
    assert_eq!(
        result.perspectives["financial"]["kpis"][1]["achievement_pct"],
        "100.0"
    );
}

#[test]
fn an_empty_perspective_scores_zero_and_a_low_overall_warns() {
    let request = ScorecardRequest::new(
        "co",
        "2026-Q2",
        vec![Kpi::new("Margin", "financial", m("20"), m("4"))],
    );
    let result = score(&request);
    assert_eq!(result.customer_score, m("0"));
    assert_eq!(result.overall_score, m("500"));
    // Preserved quirk: because a perspective score is a percentage multiplied by
    // 100 again, the 90-point "excellent" threshold is cleared by a card whose only
    // KPI reaches 20% of target, and the 70-point warning can never fire. Wording
    // kept so dashboards do not move; the scale is what needs deciding.
    assert_eq!(
        result.action_items[0],
        "Excellent performance across all perspectives"
    );
    assert_eq!(
        result.action_items[1],
        "Margin: Below target (20%) - review strategy"
    );
    assert_eq!(
        result.perspectives["customer"]["kpis"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn controls_matches_the_service() {
    let request = TestingRequest::new(
        "co",
        2026,
        vec![
            Control::new("c1", "Bank rec", "preventive", "cash").tested(40, 0),
            Control::new("c2", "Approvals", "detective", "p2p").tested(40, 2),
            Control::new("c3", "Segregation", "preventive", "p2p").tested(40, 4),
            Control::new("c4", "Reconcile", "detective", "gl").tested(20, 5),
        ],
    );
    let result = test_controls(&request);
    assert_eq!(result.effective_controls, 1);
    assert_eq!(
        result.deficient_controls, 3,
        "significant and material both count"
    );
    assert_eq!(result.significant_deficiencies, 1);
    assert_eq!(result.material_weaknesses, 1);
    assert_eq!(
        result.overall_assessment,
        "Adverse opinion - material weaknesses identified"
    );
    let levels: Vec<&str> = result
        .control_details
        .iter()
        .map(|d| d["deficiency_level"].as_str().unwrap())
        .collect();
    assert_eq!(
        levels,
        vec![
            "none",
            "deficiency",
            "significant_deficiency",
            "material_weakness"
        ]
    );
    assert_eq!(result.remediation_plan.len(), 3);
    assert_eq!(
        result.remediation_plan[2]["recommended_action"],
        "Redesign Reconcile - increase sample testing frequency"
    );
}

#[test]
fn deficiency_bands_are_inclusive_at_the_boundaries() {
    assert_eq!(
        DeficiencyLevel::from_exception_rate(&m("0")),
        DeficiencyLevel::None
    );
    assert_eq!(
        DeficiencyLevel::from_exception_rate(&m("0.05")),
        DeficiencyLevel::Deficiency
    );
    assert_eq!(
        DeficiencyLevel::from_exception_rate(&m("0.0501")),
        DeficiencyLevel::Significant
    );
    assert_eq!(
        DeficiencyLevel::from_exception_rate(&m("0.10")),
        DeficiencyLevel::Significant
    );
    assert_eq!(
        DeficiencyLevel::from_exception_rate(&m("0.1001")),
        DeficiencyLevel::Material
    );
    // an untested control counts as effective, because a zero sample cannot fail
    let request = TestingRequest::new(
        "co",
        2026,
        vec![Control::new("c1", "Not tested", "preventive", "gl").tested(0, 0)],
    );
    assert_eq!(test_controls(&request).effective_controls, 1);
}

#[test]
fn profit_matches_the_service() {
    let result = profit(m("250000"), m("180000"));
    assert_eq!(result.profit, m("70000"));
    assert_eq!(result.profit_margin, m("28"));
    // a zero revenue reports no margin rather than dividing by it
    assert_eq!(profit(m("0"), m("500")).profit_margin, m("0"));
    assert_eq!(from_cash_flow(m("900"), m("400")).net_cash_flow, m("500"));
    assert_eq!(average_profit(&[m("100000"), m("200000")]), m("150000"));
    assert_eq!(average_profit(&[]), m("0"));
}

#[test]
fn average_accounting_profit_matches_the_service() {
    let result = average_accounting_profit(m("1000000"), m("700000"), 3).expect("valid years");
    assert_eq!(result.average_annual_profit, m("100000"));
    assert_eq!(result.years, 3);
    assert!(average_accounting_profit(m("1"), m("1"), 0).is_none());
}

#[test]
fn inventory_methods_match_the_service() {
    let base = || {
        ValuationRequest::new("co", ValuationMethod::Fifo)
            .with_opening(Money::from_i64(5_000), 50)
            .with_purchases(vec![
                PurchaseRecord::new("2026-02-01", 100, Money::from_i64(110)),
                PurchaseRecord::new("2026-01-15", 100, Money::from_i64(100)),
            ])
            .with_sales(vec![SaleRecord::new(
                "2026-03-01",
                120,
                Money::from_i64(200),
            )])
    };

    let fifo = value(&ValuationRequest {
        method: ValuationMethod::Fifo,
        ..base()
    });
    assert_eq!(
        fifo.cost_of_goods_sold,
        m("12000"),
        "opening stock goes first"
    );
    assert_eq!(fifo.ending_inventory, m("14000"));
    assert_eq!(fifo.ending_qty, 130);
    assert_eq!(fifo.gross_profit, m("12000"));
    assert_eq!(fifo.gross_margin, m("50"));

    let lifo = value(&ValuationRequest {
        method: ValuationMethod::Lifo,
        ..base()
    });
    assert_eq!(
        lifo.cost_of_goods_sold,
        m("13000"),
        "newest purchases go first"
    );
    assert_eq!(lifo.ending_inventory, m("13000"));
    assert_eq!(lifo.gross_margin, m("45.83"));

    let average = value(&ValuationRequest {
        method: ValuationMethod::WeightedAverage,
        ..base()
    });
    assert_eq!(average.total_goods_available, m("26000"));
    assert_eq!(average.total_units_available, 250);
    assert_eq!(average.cost_of_goods_sold, m("12480"));
    assert_eq!(average.ending_inventory, m("13520"));
    assert_eq!(average.gross_margin, m("48"));
}

#[test]
fn realizable_values_match_the_service() {
    let nrv = net_realizable_value(
        Money::from_i64(500),
        Money::from_i64(120),
        Money::from_i64(30),
    );
    assert_eq!(nrv.net_realizable_value, m("350"));
    assert_eq!(nrv.formula, "500.00 - 120.00 - 30.00 = 350.00");

    let scrap = scrap_value(
        Money::from_i64(100_000),
        Money::from_i64(60_000),
        Money::from_i64(2_000),
        Money::from_i64(30_000),
    );
    assert_eq!(scrap.net_book_value, m("40000"));
    assert_eq!(scrap.scrap_value, m("28000"));
    assert_eq!(scrap.gain_loss_on_disposal, m("-12000"));

    let residual = residual_value(Money::from_i64(100_000), m("0.25"), 5);
    assert_eq!(residual.total_depreciation, m("125000"));
    assert_eq!(residual.residual_value, m("0"), "floored, never negative");
}

#[test]
fn fx_conversion_matches_the_service() {
    let request = ConversionRequest::new("USD", "ZAR", m("1000")).on("2026-03-01");
    let result = convert(&request, "2026-11-03").expect("known currencies");
    assert_eq!(result.rate, m("18.5"));
    assert_eq!(result.converted_amount, m("18500"));
    assert_eq!(result.rate_date, "2026-03-01");
    // an empty date falls back to the caller's date
    let undated =
        convert(&ConversionRequest::new("USD", "EUR", m("10")), "2026-11-03").expect("known");
    assert_eq!(undated.rate_date, "2026-11-03");
    assert_eq!(undated.converted_amount, m("9.2"));
    assert_eq!(rate_of("ZZZ"), None);
    assert!(convert(&ConversionRequest::new("USD", "ZZZ", m("1")), "2026-11-03").is_err());
}

#[test]
fn hedge_matches_the_service_including_its_scale_error() {
    let request = HedgeRequest::new("co", "EUR", m("400000"), m("0.75")).at_forward(m("0.95"));
    let result = hedge(&request).expect("known currency");
    assert_eq!(result.hedged_amount, m("300000"));
    assert_eq!(result.unhedged_amount, m("100000"));
    assert_eq!(
        result.hedge_cost_estimate,
        m("600"),
        "0.2% of the hedged part"
    );
    // a 3.26% move on 100,000 unhedged reports 326,086.96, not 3,260.87
    assert_eq!(result.potential_loss_unhedged.round(2), m("326086.96"));
}

#[test]
fn hedging_without_a_forward_rate_uses_the_spot_rate() {
    let request = HedgeRequest::new("co", "GBP", m("100000"), m("1"));
    let result = hedge(&request).expect("known currency");
    assert_eq!(result.forward_rate, m("0.79"));
    assert_eq!(result.potential_loss_unhedged, m("0"));
    assert!(hedge(&HedgeRequest::new("co", "ZZZ", m("1"), m("0.5"))).is_err());
}

#[test]
fn an_amount_sent_as_text_is_read_and_one_that_cannot_be_read_is_refused() {
    let asked = |cost: serde_json::Value| {
        crate::inventory::calculate_from_json(&serde_json::json!({
            "company_id": "co", "method": "fifo",
            "purchases": [{"date": "2026-01-01", "quantity": 10, "unit_cost": cost}],
            "sales": [{"date": "2026-01-02", "quantity": 4, "unit_price": "20.00"}]
        }))
    };
    let text = asked(serde_json::json!("12.50")).expect("read");
    assert_eq!(text["cost_of_goods_sold"], serde_json::json!("50.00"));
    assert_eq!(text["total_sales_revenue"], serde_json::json!("80.00"));
    assert_eq!(text, asked(serde_json::json!(12.5)).expect("read"));
    assert!(asked(serde_json::json!("12.5O")).is_err());

    let wrong = serde_json::json!({"selling_price": "1OO", "selling_cost": 5});
    assert!(crate::realizable::net_realizable_value_from_json(&wrong).is_err());
}

#[test]
fn a_count_sent_as_text_is_read_and_a_fraction_is_refused() {
    let asked = |quantity: serde_json::Value| {
        crate::inventory::calculate_from_json(&serde_json::json!({
            "purchases": [{"date": "2026-01-01", "quantity": quantity, "unit_cost": "2.50"}]
        }))
    };
    let answer = asked(serde_json::json!("10")).expect("read");
    assert_eq!(answer["ending_inventory"], "25.00");
    assert!(asked(serde_json::json!(2.5)).is_err());
    assert!(asked(serde_json::json!("ten")).is_err());
}

#[test]
fn long_amounts_keep_every_digit() {
    let long = "123456789012345678901.23";
    let result = profit(m(long), m("0.01"));
    assert_eq!(result.profit, m("123456789012345678901.22"));
    let sold = net_realizable_value(m(long), m("0"), m("0.005"));
    let answer = serde_json::to_value(sold).expect("an answer");
    assert_eq!(answer["net_realizable_value"], "123456789012345678901.225");
    let changed = convert(&ConversionRequest::new("USD", "ZAR", m(long)), "2026-11-03");
    let changed = serde_json::to_value(changed.expect("known")).expect("an answer");
    // 123,456,789,012,345,678,901.23 at 18.5 ends in .755, a tie, which goes to the even cent
    assert_eq!(changed["converted_amount"], "2283950596728395059672.76");
}
