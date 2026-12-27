#![forbid(unsafe_code)]
//! The HTTP surface answers the same payload the library does.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn call(uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = match body {
        Some(payload) => Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(payload.to_string()))
            .unwrap(),
        None => Request::builder().uri(uri).body(Body::empty()).unwrap(),
    };
    let response = vimbai_api::router().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test]
async fn health_names_the_engine_and_counts_the_calculators() {
    let (status, body) = call("/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["engine"], "rust");
    assert!(body["calculators"].as_u64().unwrap() >= 2);
}

#[tokio::test]
async fn the_list_matches_what_answers() {
    let (status, body) = call("/calculators", None).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<String> = body["calculators"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    assert!(names.contains(&"target-costing".to_string()));
    assert!(names.contains(&"internal-control-evaluation".to_string()));
}

#[tokio::test]
async fn target_costing_keeps_an_amount_larger_than_a_float_can_hold() {
    let (status, body) = call(
        "/calc/target-costing",
        Some(json!({
            "company_id": "c1",
            "product_name": "Widget",
            "target_selling_price": "123456789012345678901234.56",
            "desired_profit_margin_pct": "12.5",
            "current_cost": "100000000000000000000000.00",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // a tenth of a percent of this number would be invisible in an f64
    assert_eq!(body["target_profit"], "15432098626543209862654.32");
    assert_eq!(body["target_cost"], "108024690385802469038580.24");
}

#[tokio::test]
async fn an_unknown_calculator_says_so_and_lists_the_rest() {
    let (status, body) = call("/calc/nope", Some(json!({}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["calculators"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn controls_still_answer_through_the_wire() {
    let (status, body) = call(
        "/calc/internal-control-evaluation",
        Some(json!({
            "audit_id": "a1",
            "controls_to_test": [
                {"id": "C1", "deficiency": "none"},
                {"id": "C2", "deficiency": "material"},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["effective_controls"], 1);
    assert_eq!(body["overall_assessment"], "ineffective_with_deficiencies");
}

#[tokio::test]
async fn payment_optimization_decides_on_the_wire() {
    let (status, body) = call(
        "/calc/payment-optimization",
        Some(json!({
            "company_id": "c1",
            "available_cash": "100000",
            "payments": [
                {"payment_id": "p1", "amount": "50000", "due_date": "2026-03-31",
                 "discount_available": "1000", "discount_days": 10},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["payment_schedule"][0]["action"], "PAY_EARLY");
    // the wire keeps the decimal: a client never sees 50000.0
    assert_eq!(body["payment_schedule"][0]["amount"], "50000.00");
}

#[tokio::test]
async fn substantive_testing_projects_over_the_wire() {
    let (status, body) = call(
        "/calc/substantive-testing",
        Some(json!({
            "audit_id": "a1",
            "account_id": "acc1",
            "sample_size": 4,
            "misstatement_threshold": "50",
            "population": [
                {"item_id": "1", "amount": "1000", "misstatement": "100"},
                {"item_id": "2", "amount": "1000", "misstatement": "0"},
                {"item_id": "3", "amount": "1000", "misstatement": "0"},
                {"item_id": "4", "amount": "1000", "misstatement": "0"},
                {"item_id": "5", "amount": "1000", "misstatement": "0"},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_misstatement"], "100.00");
    assert_eq!(body["projected_misstatement"], "125.00");
    assert_eq!(body["conclusion"], "qualified");
}

#[tokio::test]
async fn divestiture_keeps_every_cent() {
    let (status, body) = call(
        "/calc/divestiture",
        Some(json!({
            "company_id": "c1",
            "subsidiary_name": "Sub",
            "disposal_method": "sale",
            "disposal_proceeds": "123456789012345678901234.56",
            "disposal_costs": "0.01",
            "carrying_value": "100000000000000000000000",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["net_proceeds"], "123456789012345678901234.55");
    assert_eq!(body["gain_or_loss"], "23456789012345678901234.55");
}

#[tokio::test]
async fn capex_budget_funds_against_an_exact_remainder() {
    let (status, body) = call(
        "/calc/capital-expenditure-budget",
        Some(json!({
            "company_id": "c1",
            "budget_year": "2026",
            "total_capex_budget": "123456789012345678901.01",
            "projects": [
                {"project_id": "a", "project_name": "A", "priority": 1,
                 "initial_investment": "123456789012345678900.99",
                 "annual_cash_flow": "1000", "project_life": "2"},
                {"project_id": "b", "project_name": "B", "priority": 2,
                 "initial_investment": "0.02", "annual_cash_flow": "5", "project_life": "2"},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // the two cents left over fund the second project exactly
    assert_eq!(body["funded_projects"].as_array().unwrap().len(), 2);
    assert_eq!(body["budget_year"], "2026");
}

#[tokio::test]
async fn eps_keeps_whole_shares_and_exact_cents() {
    let (status, body) = call(
        "/calc/eps",
        Some(json!({
            "company_id": "c1",
            "period": "2026",
            "net_profit_attributable": "123456789012345678901234.56",
            "weighted_average_shares": "1000",
            "discontinued_operations_profit": "0",
            "potential_dilutive_shares": [
                {"id": "o1", "number_of_options": "10000",
                 "exercise_price": "40", "average_market_price": "50"}
            ],
            "anti_dilutive_items": [],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // 20% of the options are free shares, exactly, and the count stays an integer
    assert_eq!(body["dilutive_effect"], 2000);
    assert_eq!(body["diluted_shares"], 3000);
    assert_eq!(body["period"], "2026");
    // 123,456,789,012,345,678,901,234.56 / 1,000 keeps every cent
    assert_eq!(body["basic_eps"], "123456789012345678901.2346");
}

#[tokio::test]
async fn du_pont_decomposes_and_calls_the_industry_gap() {
    let (status, body) = call(
        "/calc/du-pont",
        Some(json!({
            "company_id": "c1", "period": "2026",
            "revenue": 1_000_000.0, "net_income": 120_000.0, "ebt": 160_000.0,
            "ebit": 200_000.0, "total_assets": 800_000.0, "total_equity": 400_000.0,
            "total_debt": 400_000.0, "industry_avg_roe": 15,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let metrics = &body["du_pont_metrics"];
    assert_eq!(metrics["net_profit_margin"], "0.1200");
    assert_eq!(metrics["asset_turnover"], "1.2500");
    assert_eq!(metrics["financial_leverage"], "2.0000");
    // the three factors multiply back to ROE
    assert_eq!(metrics["return_on_equity"], "0.3000");
    assert_eq!(body["conclusions"]["profitability"], "Strong");
    assert_eq!(body["peer_comparison"]["vs_industry"], "15.00");
}

#[tokio::test]
async fn turnover_reports_a_whole_day_count() {
    let (status, body) = call(
        "/calc/asset-turnover",
        Some(json!({
            "company_id": "c1", "period": "2026",
            "revenue": 900_000.0, "cost_of_goods_sold": 600_000.0,
            "total_assets": 500_000.0, "fixed_assets": 200_000.0,
            "current_assets": 300_000.0, "current_liabilities": 150_000.0,
            "accounts_receivable": 120_000.0, "inventory": 90_000.0,
            "accounts_payable": 80_000.0,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["turnover_metrics"]["total_asset_turnover"], "1.80");
    // dso 48.67 + dio 54.75 - dpo 48.67, truncated to whole days
    assert_eq!(body["turnover_metrics"]["cash_conversion_cycle"], 54);
    assert_eq!(body["efficiency_assessment"], "efficient");
}

#[tokio::test]
async fn croic_keeps_free_cash_flow_exact_for_a_huge_company() {
    let (status, body) = call(
        "/calc/croic",
        Some(json!({
            "company_id": "c1",
            // a quadrillion, with cents the double type could not hold
            "operating_cash_flow": "1234567890123456.78",
            "capital_expenditures": "234567890123.45",
            "total_assets": "9999999999999999.99",
            "current_liabilities": "1000000000000.00",
            "tax_rate": "0.25",
            "periods": ["2024", "2025"],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // the subtraction keeps every cent, and the ratio is only rounded on the way out
    assert_eq!(
        body["current_croic"]["free_cash_flow"],
        "1234333322233333.33"
    );
    assert_eq!(
        body["current_croic"]["invested_capital"],
        "9998999999999999.99"
    );
    // about 0.1234 of invested capital: past 0.10, short of 0.15
    assert_eq!(body["current_croic"]["capital_efficiency_rating"], "good");
    // the two earlier years were only named, so nothing is known of them
    assert_eq!(
        body["missing_figures"],
        json!(["history: 2024", "history: 2025"])
    );
}

#[tokio::test]
async fn eva_charges_exact_capital_and_makes_up_no_segments() {
    let (status, body) = call(
        "/calc/eva",
        Some(json!({
            "company_id": "c1", "period": "2026",
            "ebit": 900_000.0, "tax_rate": 0.25,
            "total_assets": 5_000_000.0, "current_liabilities": 1_000_000.0,
            "debt": 2_000_000.0, "equity": 3_000_000.0,
            "cost_of_debt": 0.06, "cost_of_equity": 0.12,
            "expected_growth": 0.05,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let metrics = &body["eva_metrics"];
    assert_eq!(metrics["invested_capital"], "4000000.00");
    assert_eq!(metrics["weighted_average_cost_of_capital"], "0.0900");
    assert_eq!(metrics["net_operating_profit_after_tax"], "675000.00");
    assert_eq!(metrics["capital_charge"], "360000.00");
    assert_eq!(metrics["economic_value_added"], "315000.00");
    assert_eq!(body["wealth_created"], true);
    // nothing was sent to compare it with, and no part of it was given to a segment
    assert!(body["eva_momentum"].is_null());
    assert!(body["eva_by_segment"].is_null());
}

#[tokio::test]
async fn amortization_charges_exact_decimals_down_to_the_cent() {
    let (status, body) = call(
        "/calc/amortization",
        Some(json!({
            "company_id": "c1",
            "period_start": "2026-01-01",
            "period_end": "2026-12-31",
            "intangibles": [
                {"intangible_id": "i1", "type": "software", "cost": 48000.0,
                 "residual_value": 0.0, "useful_life_years": 4,
                 "accumulated_amortization": 10000.0, "rate": 0.25, "method": "straight_line"},
                // a cost whose reducing-balance charge does not divide evenly
                {"intangible_id": "i2", "type": "patent", "cost": "123456.79",
                 "residual_value": "5678.91", "useful_life_years": 7,
                 "accumulated_amortization": "20000.05", "rate": "0.2",
                 "method": "reducing_balance"},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["period"]["start"], "2026-01-01");
    let patent = &body["schedules"][1];
    // (123456.79 - 20000.05) * 0.2 = 20691.348, to the cent
    assert_eq!(patent["annual_amortization"], "20691.35");
    assert_eq!(patent["monthly_amortization"], "1724.28");
    assert_eq!(patent["net_book_value"], "82765.39");
    // totals are summed as decimals, not folded in a double
    assert_eq!(body["total_amortization"], "32691.35");
    assert_eq!(body["total_net_book_value"], "108765.39");
}

#[tokio::test]
async fn depreciation_totals_the_register_as_decimals() {
    let (status, body) = call(
        "/calc/depreciation",
        Some(json!({
            "company_id": "c1",
            "method": "straight_line",
            "period_start": "2026-01-01", "period_end": "2026-12-31",
            "assets": [
                {"asset_id": "a1", "cost": 10000.0, "salvage": 1000.0, "useful_life_years": 5},
                {"asset_id": "a2", "cost": "1234567.89", "salvage": "1234.56",
                 "useful_life_years": 7},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // (1234567.89 - 1234.56) / 7 = 176190.4757..., to the cent
    assert_eq!(
        body["asset_depreciation"][1]["annual_depreciation"],
        "176190.48"
    );
    // 1800 + 176190.4757 = 177990.4757: the register total is exact before rounding
    assert_eq!(body["total_depreciation"], "177990.48");
    // the forecast is what the register charges in each year, not the shipped total * 0.9: both assets are still
    // inside their lives in year one, so year one charges what the whole register charges
    assert_eq!(body["schedule"][0]["depreciation"], "177990.48");
    assert_eq!(body["schedule"][4]["depreciation"], "177990.48");
    assert_eq!(body["schedule"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn depreciation_method_walks_the_carrying_amount_down() {
    let (status, body) = call(
        "/calc/depreciation-method",
        Some(json!({
            "cost": "1234567.89", "salvage_value": "1234.56",
            "useful_life": 7, "method": "double_declining",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["annual_depreciation"], "352733.68");
    // the schedule keeps the name the endpoint has always published
    assert_eq!(body["depreciation_schedule"][1]["accumulated"], "604686.31");
    assert_eq!(body["depreciation_schedule"][1]["book_value"], "629881.58");
    assert_eq!(body["depreciation_schedule"].as_array().unwrap().len(), 7);
}

#[tokio::test]
async fn fixed_assets_reports_a_register_in_decimals() {
    let (status, body) = call(
        "/calc/fixed-assets",
        Some(json!({
            "company_id": "c1",
            "capital_budget": "200000.00",
            "target_capitalization_rate": "0.4",
            "assets": [
                {"asset_id": "a1", "asset_name": "Truck", "category": "vehicle",
                 "purchase_date": "2022-01-01", "purchase_cost": 60000.0, "salvage_value": 6000.0,
                 "useful_life_years": 5, "depreciation_method": "straight_line",
                 "accumulated_depreciation": 36000.0},
                {"asset_id": "a2", "asset_name": "Rig", "category": "equipment",
                 "purchase_date": "2021-06-30", "purchase_cost": "1234567.89",
                 "salvage_value": "12345.67", "useful_life_years": 10,
                 "depreciation_method": "straight_line",
                 "accumulated_depreciation": "458123.45"},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // 60000.00 + 1234567.89 summed as a decimal, not folded in a double
    assert_eq!(body["asset_summary"]["total_cost"], "1294567.89");
    assert_eq!(body["asset_summary"]["net_book_value"], "800444.44");
    // (1234567.89 - 12345.67) / 10 = 122222.222, to the cent
    assert_eq!(
        body["depreciation_schedule"][1]["annual_depreciation"],
        "122222.22"
    );
    assert_eq!(body["asset_category_analysis"][1]["net_value"], "776444.44");
    // replacement needs are a tenth of cost, expansion a third of the budget
    assert_eq!(
        body["capital_expenditure_plan"]["replacement_needs"],
        "129456.79"
    );
    assert_eq!(
        body["capital_expenditure_plan"]["expansion_allocations"],
        "60000.00"
    );
}

#[tokio::test]
async fn goodwill_impairment_caps_the_loss_at_goodwill_first() {
    let (status, body) = call(
        "/calc/goodwill",
        Some(json!({
            "company_id": "c1", "fiscal_year": 2026, "test_method": "higher_of",
            "cgu": {"name": "cgu1", "carrying_value": "1000.00", "fair_value": "700.00",
                    "value_in_use": "750.00", "goodwill_allocated": "200.00"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["recoverable_amount"], "750.00");
    assert_eq!(body["impairment_loss"], "250.00");
    assert_eq!(body["goodwill_impaired"], "200.00");
    assert_eq!(body["other_assets_impaired"], "50.00");
    assert_eq!(body["post_impairment_carrying"], "750.00");
    assert_eq!(body["is_impaired"], true);

    // a one-cent shortfall is a real impairment, and it hits goodwill only
    let (_, cent) = call(
        "/calc/goodwill",
        Some(json!({
            "company_id": "c1", "fiscal_year": 2026, "test_method": "fair_value_only",
            "cgu": {"name": "cgu2", "carrying_value": "1234567.89", "fair_value": "1234567.88",
                    "value_in_use": "900000.00", "goodwill_allocated": "250000.00"},
        })),
    )
    .await;
    assert_eq!(cent["impairment_loss"], "0.01");
    assert_eq!(cent["other_assets_impaired"], "0.00");
    assert_eq!(cent["post_impairment_carrying"], "1234567.88");
}

#[tokio::test]
async fn inventory_valuation_costs_the_same_register_the_same_way() {
    let register = json!({
        "company_id": "c1", "method": "fifo",
        "opening_inventory": 5000.0, "opening_qty": 50,
        "purchases": [
            {"date": "2026-02-01", "quantity": 100, "unit_cost": 110.0},
            {"date": "2026-01-15", "quantity": 100, "unit_cost": 100.0},
        ],
        "sales": [{"date": "2026-03-01", "quantity": 120, "unit_price": 200.0}],
    });
    let (status, body) = call("/calc/inventory-valuation", Some(register)).await;
    assert_eq!(status, StatusCode::OK);
    // opening stock goes first: 50 @ 100 plus 70 of the January layer
    assert_eq!(body["cost_of_goods_sold"], "12000.00");
    assert_eq!(body["ending_inventory"], "14000.00");
    assert_eq!(body["gross_margin"], "50.00");
}

#[tokio::test]
async fn inventory_lifo_book_value_is_exact_even_on_a_cent_tie() {
    // total cost 10142.494, LIFO cogs 9041.949, so book value is 1100.545.
    // The Python service folds this in a double, lands a hair above the tie and
    // rounds up to 1100.55. Exactly, it is a tie, and a tie rounds to even.
    let (status, body) = call(
        "/calc/inventory-valuation",
        Some(json!({
            "company_id": "c1", "method": "lifo",
            "opening_inventory": 1000.55, "opening_qty": 3,
            "purchases": [
                {"date": "2026-02-01", "quantity": 7, "unit_cost": 1234.567},
                {"date": "2026-01-15", "quantity": 5, "unit_cost": 99.995},
            ],
            "sales": [{"date": "2026-03-01", "quantity": 11, "unit_price": 2000.0}],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_goods_available"], "10142.49");
    assert_eq!(body["cost_of_goods_sold"], "9041.95");
    assert_eq!(body["ending_inventory"], "1100.54");
}

#[tokio::test]
async fn net_realizable_value_subtracts_at_cost() {
    let (status, body) = call(
        "/calc/net-realizable-value",
        Some(json!({
            "selling_Price": 500.0, "Completion_Cost": 120.0, "selling_cost": 30.0,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["net_realizable_value"], "350.00");
    assert_eq!(body["formula"], "500.00 - 120.00 - 30.00 = 350.00");

    // two subtractions that land on a round figure, exactly
    let (_, drift) = call(
        "/calc/net-realizable-value",
        Some(json!({"selling_price": 100.10, "completion_cost": 15.05, "selling_cost": 5.02})),
    )
    .await;
    assert_eq!(drift["net_realizable_value"], "80.03");

    // where a double runs out of room: 0.3 - 0.1 - 0.1 is 0.09999999999999998
    // in Python, and a tenth of a unit here
    let (_, tenth) = call(
        "/calc/net-realizable-value",
        Some(json!({"selling_price": 0.3, "completion_cost": 0.1, "selling_cost": 0.1})),
    )
    .await;
    assert_eq!(tenth["net_realizable_value"], "0.10");
}

#[tokio::test]
async fn nrv_scrap_residual_and_write_down_paths_answer() {
    let (_, scrap) = call(
        "/calc/nrv-scrap-value",
        Some(json!({
            "original_cost": 100000, "accumulated_depreciation": 60000,
            "disposal_cost": 2000, "proceeds_from_sale": 30000,
        })),
    )
    .await;
    assert_eq!(scrap["net_book_value"], "40000.00");
    assert_eq!(scrap["scrap_value"], "28000.00");
    assert_eq!(scrap["gain_loss_on_disposal"], "-12000.00");

    let (_, residual) = call(
        "/calc/nrv-residual-value",
        Some(json!({"original_cost": 100000, "depreciation_rate": 0.25, "useful_life_years": 5})),
    )
    .await;
    assert_eq!(residual["total_depreciation"], "125000.00");
    assert_eq!(residual["residual_value"], "0.00");

    let (_, inventory) = call(
        "/calc/nrv-inventory",
        Some(json!({
            "estimated_selling_price": 250, "estimated_completion_cost": 40,
            "estimated_selling_expenses": 10,
        })),
    )
    .await;
    assert_eq!(inventory["net_realizable_value"], "200.00");

    let (_, compared) = call(
        "/calc/nrv-compare-cost",
        Some(json!({"cost": 100, "selling_price": 100, "completion_cost": 10, "selling_cost": 5})),
    )
    .await;
    assert_eq!(compared["net_realizable_value"], "85.00");
    assert_eq!(compared["lower_of_cost_or_nrv"], "85.00");
    assert_eq!(compared["write_down_required"], true);
    assert_eq!(compared["write_down_amount"], "15.00");

    // a non-positive NRV leaves the cost in place rather than valuing stock at nil
    let (_, nil) = call(
        "/calc/nrv-compare-cost",
        Some(json!({"cost": 100, "selling_price": 50, "completion_cost": 60, "selling_cost": 5})),
    )
    .await;
    assert_eq!(nil["lower_of_cost_or_nrv"], "100.00");
    assert_eq!(nil["write_down_amount"], "115.00");
}

#[tokio::test]
async fn consolidation_answers_in_the_shape_the_service_published() {
    let (status, body) = call(
        "/calc/consolidation",
        Some(json!({
            "parent_company_id": "parent-seam",
            "period": "2026",
            "parent_financial_data": {"revenue": 10000000, "profit": 1500000, "assets": 50000000, "liabilities": 30000000},
            "goodwill_amortization": 50000,
            "subsidiaries": [
                {"subsidiary_id": "s1", "subsidiary_name": "Trading sub", "ownership_percentage": 80,
                 "non_controlling_interests_percentage": 20,
                 "financial_data": {"revenue": 2000000, "profit": 300000, "assets": 5000000, "liabilities": 2500000}},
                {"subsidiary_id": "s2", "subsidiary_name": "Loss-making sub", "ownership_percentage": 100,
                 "non_controlling_interests_percentage": 0,
                 "financial_data": {"revenue": 1200000, "profit": -150000, "assets": 3000000, "liabilities": 1000000}}
            ],
            "intercompany_transactions": [
                {"transaction_id": "t1", "transaction_type": "sale", "amount": 200000},
                {"transaction_id": "t2", "transaction_type": "dividend", "amount": 50000}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["consolidated_profit"]["subsidiary_profits"]["s1"],
        "240000.00"
    );
    assert_eq!(
        body["consolidated_profit"]["subsidiary_profits"]["s2"],
        "-150000.00"
    );
    assert_eq!(
        body["consolidated_profit"]["goodwill_amortization"],
        "50000.00"
    );
    // only sales come out of revenue; the dividend does not
    assert_eq!(
        body["consolidated_revenue"]["intercompany_sales_elimination"],
        "200000.00"
    );
    assert_eq!(body["elimination_count"], 2);
    let sheet = &body["consolidated_balance_sheet"];
    assert_eq!(sheet["total_assets"], "58000000.00");
    // nobody sent the split into long and short term or a cash flow, so there is none
    assert!(sheet.get("non_current_assets").is_none());
    assert!(body.get("consolidated_cash_flow").is_none());
    assert_eq!(body["missing_figures"], json!([]));
}

#[tokio::test]
async fn options_pricing_answers_in_the_shape_the_service_published() {
    let (status, body) = call(
        "/calc/options-pricing",
        Some(json!({
            "company_id": "options-seam",
            "current_spot": 100.0,
            "options": [
                {"option_type": "call", "strike_price": 100.0, "spot_price": 100.0,
                 "time_to_expiry": 1.0, "volatility": 0.2, "risk_free_rate": 0.05, "notional": 10000},
                {"option_type": "put", "strike_price": 110.0, "spot_price": 100.0,
                 "time_to_expiry": 0.5, "volatility": 0.25, "risk_free_rate": 0.03, "notional": 5000}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let valuation = &body["option_valuations"][0];
    assert_eq!(valuation["premium"], "10.4506");
    assert_eq!(valuation["time_value"], "10.4506");
    assert_eq!(body["portfolio_summary"]["option_count"], 2);
    assert_eq!(body["option_valuations"][1]["moneyness"], "ITM");
    assert!(body["recommendations"].is_array());
}

#[tokio::test]
async fn the_cost_accounting_endpoints_all_answer() {
    // One call per route the services published, with the request shape the
    // extension was already taking. The maths is held to Python by the seam tests;
    // what these check is that each route is wired to its own endpoint.
    let cases: Vec<(&str, serde_json::Value)> = vec![
        (
            "activity-based-costing-calculate",
            json!({
                "company_id": "comp-9",
                "activities": [
                    {"activity_id": "machining", "activity_name": "Machining", "activity_type": "unit_level",
                     "cost_pool": 10000, "cost_driver": "machine_hours", "driver_volume": 1000},
                    {"activity_id": "setup", "activity_name": "Setup", "activity_type": "batch_level",
                     "cost_pool": 5000, "cost_driver": "batches", "driver_volume": 50},
                    {"activity_id": "design", "activity_name": "Design", "activity_type": "product_level",
                     "cost_pool": 2000, "cost_driver": "designs", "driver_volume": 0}
                ],
                "products": [
                    {"product_id": "p1", "product_name": "Widget",
                     "unit_level_drivers": {"machining": 120}, "batch_level_drivers": {"setup": 4},
                     "product_level_activities": {"design": 250.0}},
                    {"product_id": "p2", "product_name": "Gadget",
                     "unit_level_drivers": {"machining": 45, "idle": 7}, "batch_level_drivers": {},
                     "product_level_activities": {}}
                ]
            }),
        ),
        (
            "throughput-accounting-analyze",
            json!({
                "company_id": "comp-1", "operating_expenses": 150000.0,
                "products": [{"name": "Widget", "selling_price": 50.0, "material_cost": 20.0,
                              "demand": 400, "time_on_constraint": 5.0}],
                "available_constraint_minutes": 1000
            }),
        ),
        (
            "standard-cost-material-standard",
            json!({
                "standard_price_per_unit": 20.0, "standard_quantity": 300
            }),
        ),
        (
            "standard-cost-labour-standard",
            json!({
                "standard_rate_per_hour": 15.0, "standard_hours": 40
            }),
        ),
        (
            "standard-cost-overhead-standard",
            json!({
                "overhead_rate": 1110.0, "standard_activity_level": 6
            }),
        ),
        (
            "standard-cost-total-standard",
            json!({
                "standard_direct_material": 6000.0, "standard_direct_labour": 600.0, "standard_overhead": 6660.0
            }),
        ),
        (
            "standard-cost-per-unit",
            json!({
                "standard_material_cost": 6000.0, "standard_labour_cost": 600.0,
                "standard_overhead": 6660.0, "units_produced": 300
            }),
        ),
        (
            "standard-cost-variance-analysis",
            json!({
                "standard_cost": 13260.0, "actual_cost": 13000.0
            }),
        ),
        (
            "actual-cost-material-actual",
            json!({
                "actual_quantity": 320, "actual_price_per_unit": 19.0
            }),
        ),
        (
            "actual-cost-labour-actual",
            json!({
                "actual_hours": 400, "actual_rate_per_hour": 15.0
            }),
        ),
        (
            "actual-cost-total-actual",
            json!({
                "actual_direct_material": 6120.0, "actual_direct_labour": 5888.0, "actual_overhead": 3200.0
            }),
        ),
        (
            "actual-cost-compare-to-budget",
            json!({
                "actual_cost": 15208.0, "budgeted_cost": 16000.0
            }),
        ),
        (
            "actual-cost-variance-breakdown",
            json!({
                "actual_material": 6120.0, "budgeted_material": 6000.0,
                "actual_labour": 5888.0, "budgeted_labour": 6000.0,
                "actual_overhead": 3200.0, "budgeted_overhead": 4000.0
            }),
        ),
        (
            "budgeted-cost-create",
            json!({
                "department": "Assembly", "period": "2026-Q1",
                "direct_material": 12000, "direct_labour": 4500, "overhead": 1500
            }),
        ),
        (
            "budgeted-cost-flexible-budget",
            json!({
                "fixed_cost": 40000.0, "variable_cost_per_unit": 12.0,
                "actual_output": 5000, "budgeted_output": 4000
            }),
        ),
        (
            "budgeted-cost-total-budget",
            json!({
                "budgeted_costs": [{"item": "material", "amount": 12000}, {"item": "labour", "amount": 4500},
                                   {"item": "overhead"}]
            }),
        ),
        (
            "budgeted-cost-compare-output",
            json!({
                "budgeted_units": 4000, "actual_units": 4800, "budgeted_cost_per_unit": 24
            }),
        ),
        (
            "budgeted-cost-cost-breakdown",
            json!({
                "total_budgeted_cost": 18000.0, "material_percent": 60.0,
                "labour_percent": 25.0, "overhead_percent": 15.0
            }),
        ),
        (
            "prime-cost-calculate",
            json!({
                "product_id": "p1", "period": "2026-01",
                "direct_materials": 5000.0, "direct_labor": 2000.0, "direct_expenses": 500.0
            }),
        ),
        (
            "prime-cost-calculate-with-items",
            json!({
                "product_id": "p1", "period": "2026-01",
                "items": [{"item_name": "steel", "item_type": "material", "amount": 5000.0},
                          {"item_name": "fitting", "item_type": "labor", "amount": 2000.0}]
            }),
        ),
        (
            "cost-centre-summary-generate",
            json!({
                "cost_centre_id": "cc1",
                "period": "2026-01",
                "costs": [{"cost_centre_id": "cc1", "cost_code": "M-100", "cost_description": "steel",
                           "amount": 1200.0, "cost_type": "material", "period": "2026-01"}]
            }),
        ),
        (
            "overhead-apportionment-apportion",
            json!({
                "overhead_id": "o1",
                "overhead_name": "rent",
                "total_amount": 3000.0,
                "basis": "floor_area",
                "period": "2026-01",
                "cost_centre_data": [
                    {"cost_centre_id": "cc1", "cost_centre_name": "Assembly", "floor_area": 300.0},
                    {"cost_centre_id": "cc2", "cost_centre_name": "Finishing", "floor_area": 100.0}
                ]
            }),
        ),
        (
            "limiting-factor-analyze",
            json!({
                "limiting_factor": "machine_hours",
                "factor_type": "machine_hours",
                "total_available": 1000.0,
                "products": [
                    {"product_id": "p1", "product_name": "Widget", "demand": 600.0,
                     "contribution_per_unit": 20.0, "factor_per_unit": 2.0}
                ]
            }),
        ),
        (
            "limiting-factor-compare-products",
            json!({
                "limiting_factor": "machine_hours",
                "factor_type": "machine_hours",
                "total_available": 1000.0,
                "products": [
                    {"product_id": "p1", "product_name": "Widget", "demand": 600.0,
                     "contribution_per_unit": 20.0, "factor_per_unit": 2.0},
                    {"product_id": "p2", "product_name": "Gadget", "demand": 400.0,
                     "contribution_per_unit": 15.0, "factor_per_unit": 1.0}
                ]
            }),
        ),
        (
            "order-acceptance-analyze",
            json!({
                "order_id": "o-1", "product_id": "p1", "product_name": "Widget",
                "customer_name": "Acme", "normal_selling_price": 25.0, "offered_price": 18.0,
                "variable_cost_per_unit": 12.0, "units_requested": 5000.0,
                "full_cost_per_unit": 16.0, "incremental_fixed_costs": 2000.0
            }),
        ),
        (
            "order-acceptance-one-time-order",
            json!({
                "product_name": "Widget", "offered_price": 140.0, "variable_cost_per_unit": 120.0,
                "units": 2000.0, "has_spare_capacity": false
            }),
        ),
    ];

    for (route, payload) in cases {
        let (status, body) = call(&format!("/calc/{route}"), Some(payload)).await;
        assert_eq!(status, StatusCode::OK, "{route}: {body}");
        let object = body
            .as_object()
            .unwrap_or_else(|| panic!("{route}: {body}"));
        assert!(!object.is_empty(), "{route} answered nothing");
        assert!(object.get("error").is_none(), "{route}: {body}");
    }

    // and a figure that only the right activity pool produces
    let (status, body) = call(
        "/calc/activity-based-costing-calculate",
        Some(json!({
            "company_id": "comp-9",
            "activities": [{"activity_id": "machining", "activity_name": "Machining",
                            "activity_type": "unit_level", "cost_pool": 10000,
                            "cost_driver": "machine_hours", "driver_volume": 1000}],
            "products": [{"product_id": "p1", "product_name": "Widget",
                          "unit_level_drivers": {"machining": 120}, "batch_level_drivers": {},
                          "product_level_activities": {}}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["activity_rates"][0]["rate_per_driver"], "10.0000");
    assert_eq!(body["product_costs"][0]["unit_level_cost"], "1200.00");
}

#[tokio::test]
async fn a_query_string_answers_the_cost_endpoints_the_way_their_body_does() {
    // standard-cost was published as `POST /variance-analysis?standard_cost=...`,
    // so a client that called it has query parameters rather than a body.
    let (status, body) = call(
        "/calc/standard-cost-variance-analysis?standard_cost=13260&actual_cost=13000",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, sent) = call(
        "/calc/standard-cost-variance-analysis",
        Some(json!({"standard_cost": 13260.0, "actual_cost": 13000.0})),
    )
    .await;
    assert_eq!(body, sent);

    // and a body still wins where both are given
    let (status, filled) = call(
        "/calc/standard-cost-variance-analysis?standard_cost=1",
        Some(json!({"standard_cost": 13260.0, "actual_cost": 13000.0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filled, sent);
}

#[tokio::test]
async fn the_cost_of_capital_endpoints_answer() {
    let (status, body) = call(
        "/calc/cost-of-capital-calculate?interest_rate=0.08&risk_premium=0.03",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_cost_of_capital"], "0.11");

    let (status, body) = call(
        "/calc/cost-of-capital-wacc",
        Some(json!({"equity_value": 600000.0, "cost_of_equity": 0.12,
                    "debt_value": 400000.0, "cost_of_debt": 0.08, "tax_rate": 25.0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_capital"], "1000000.00");
    assert_eq!(body["after_tax_cost_debt"], "0.06");
    assert_eq!(body["wacc"], "0.096000");
    assert_eq!(body["wacc_percent"], "9.60%");

    // no capital is answered, not refused: the service returned a 200 with an error
    let (status, body) = call(
        "/calc/cost-of-capital-wacc",
        Some(json!({"equity_value": 0.0, "debt_value": 0.0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["error"], "Total capital cannot be zero");

    // a deposit of 10000 at 5% for 90 days, at a bank that counts 360
    let (status, body) = call(
        "/calc/interest-between-dates",
        Some(json!({"principal": "10000", "rate_percent": "5", "from": "2026-01-01", "to": "2026-04-01", "day_count": "actual/360"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["interest"], "125.00");

    let (status, body) = call(
        "/calc/cost-of-capital-compound-rate",
        Some(json!({"present_value": 1000.0, "future_value": 1610.51, "years": 5})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["compound_rate"], "0.100000");
    assert_eq!(body["rate_percent"], "10.00%");

    let (status, body) = call(
        "/calc/cost-of-capital-from-percent?interest_rate_percent=8&risk_premium_percent=3",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total_rate_decimal"], "0.11");

    let (status, body) = call("/calc/cost-of-capital-list", Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["standard_rates"].as_array().map(|r| r.len()), Some(4));

    let (status, body) = call(
        "/calc/cost-of-capital-simple-rate",
        Some(json!({"principal": 1000.0, "amount_after": 1150.0, "years": 3})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["simple_rate"], "0.050000");
}
