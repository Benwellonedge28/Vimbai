#![forbid(unsafe_code)]
//! accounting-standards-service answers at the prefix it publishes.
//!
//! The standards catalogue and the organisation records already lived in the accounting crate, hung off a table the
//! router builds for two prefixes. What these tests pin is that the addresses the service published are the ones that
//! answer: /accounting-standards/standards and its comparison and categories, the configuration a Book keeps for an
//! organisation, activating a standard, and the compliance check with the history it leaves behind.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

async fn call(
    graph: Arc<MemoryGraph>,
    method: Method,
    uri: &str,
    payload: Option<Value>,
) -> (StatusCode, Value) {
    let router = vimbai_api::records::router(graph);
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", "book-1");
    let body = match payload {
        Some(value) => Body::from(value.to_string()),
        None => Body::empty(),
    };
    let response = router.oneshot(request.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 2_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn the_published_standards_address_lists_the_catalogue() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, body) = call(graph, Method::GET, "/accounting-standards/standards", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let standards = body["standards"]
        .as_array()
        .or_else(|| body.as_array())
        .expect("a list of standards");
    assert!(
        standards.len() > 3,
        "the catalogue is more than a placeholder: {body}"
    );
    assert!(
        standards.iter().any(|standard| standard["code"] == "IFRS"),
        "IFRS is in the catalogue: {body}"
    );
}

#[tokio::test]
async fn a_region_filter_narrows_the_catalogue_rather_than_being_ignored() {
    let graph = Arc::new(MemoryGraph::new());
    let (_, all) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/standards",
        None,
    )
    .await;
    let (status, us) = call(
        graph,
        Method::GET,
        "/accounting-standards/standards?region=us",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{us}");
    let count = |body: &Value| {
        body["standards"]
            .as_array()
            .or_else(|| body.as_array())
            .map(Vec::len)
            .unwrap_or(0)
    };
    assert!(
        count(&us) < count(&all),
        "us should be a subset: {us} vs {all}"
    );
}

#[tokio::test]
async fn categories_and_comparison_answer_at_the_addresses_they_publish() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, categories) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/standards/categories",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{categories}");
    assert!(
        !categories.is_null(),
        "the categories answer with something"
    );

    let (status, compared) = call(
        graph,
        Method::GET,
        "/accounting-standards/standards/comparison?standard_1=ifrs&standard_2=us_gaap",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{compared}");
    assert!(
        compared["standard_1"].is_object() && compared["standard_2"].is_object(),
        "both sides of the comparison come back: {compared}"
    );
}

#[tokio::test]
async fn an_organisation_keeps_its_configuration_and_can_activate_a_standard() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, configured) = call(
        Arc::clone(&graph),
        Method::POST,
        "/accounting-standards/organizations/org-1/configuration",
        Some(json!({
            "organization_name": "Kiln Works",
            "primary_standard": "ifrs",
            "selected_standards": ["ifrs"],
            "reporting_currency": "USD",
            "fiscal_year_end": "12-31",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{configured}");

    let (status, read_back) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/organizations/org-1/configuration",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read_back}");
    assert!(
        read_back.to_string().contains("ifrs"),
        "the standard that was configured comes back: {read_back}"
    );

    let (status, activated) = call(
        Arc::clone(&graph),
        Method::POST,
        "/accounting-standards/organizations/org-1/standards/uk_gaap/activate",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{activated}");
    assert_eq!(activated["status"], "activated");

    // the toggle lands on the configuration the caller can read back, not on a second record
    let (_, after) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/organizations/org-1/configuration",
        None,
    )
    .await;
    assert!(
        after.to_string().contains("uk_gaap"),
        "the activated standard is in the configuration: {after}"
    );
}

#[tokio::test]
async fn a_compliance_check_is_recorded_and_then_listed_in_the_history() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, checked) = call(
        Arc::clone(&graph),
        Method::POST,
        "/accounting-standards/organizations/org-1/compliance/check",
        Some(json!({
            "standard_type": "ifrs",
            "check_date": "2026-09-30",
            "validation_results": [
                {"rule": "balance_sheet_balances", "passed": true},
                {"rule": "revenue_recognised_on_delivery", "passed": false},
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{checked}");

    let (status, history) = call(
        graph,
        Method::GET,
        "/accounting-standards/organizations/org-1/compliance/history",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert!(
        history.to_string().contains("2026-09-30"),
        "the check just made is in the history: {history}"
    );
}

#[tokio::test]
async fn a_standard_is_read_by_type_with_its_requirements_and_measurement_guide() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, one) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/standards/ifrs",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{one}");
    assert!(one.to_string().contains("ifrs"), "{one}");

    let (status, requirements) = call(
        Arc::clone(&graph),
        Method::GET,
        "/accounting-standards/standards/ifrs/requirements",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{requirements}");

    let (status, guide) = call(
        graph,
        Method::GET,
        "/accounting-standards/standards/ifrs/measurement-guide",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{guide}");
    assert!(!guide.is_null());
}

#[tokio::test]
async fn missing_evidence_is_not_assessed() {
    let graph = Arc::new(MemoryGraph::new());
    let path = "/accounting-standards/organizations/org-1/compliance/check";
    // nothing supplied: nothing has passed
    let (status, empty) = call(
        Arc::clone(&graph),
        Method::POST,
        path,
        Some(
            json!({"standard_type": "ifrs", "check_date": "2026-09-30", "validation_results": []}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{empty}");
    let total = empty["total_checks"].as_u64().unwrap();
    assert!(total > 1, "{empty}");
    assert_eq!(empty["passed"], json!(0), "{empty}");
    assert_eq!(empty["not_assessed"], json!(total), "{empty}");

    // a mixed list: what is stated is attested by the person, the rest is still not assessed
    let first = empty["checks"][0]["requirement"]
        .as_str()
        .unwrap()
        .to_owned();
    let second = empty["checks"][1]["requirement"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, mixed) = call(
        Arc::clone(&graph),
        Method::POST,
        path,
        Some(
            json!({"standard_type": "ifrs", "check_date": "2026-10-31", "validation_results": [
                {"code": first, "status": "pass"},
                {"code": second, "passed": false, "finding": "revenue recognised before delivery"},
            ]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{mixed}");
    assert_eq!(mixed["passed"], json!(1), "{mixed}");
    assert_eq!(mixed["failed"], json!(1), "{mixed}");
    assert_eq!(mixed["not_assessed"], json!(total - 2), "{mixed}");
    assert_eq!(mixed["checks"][0]["evidence"], json!("attested"), "{mixed}");
    assert_eq!(mixed["checks"][2]["evidence"], json!("none"), "{mixed}");
    assert_ne!(mixed["run_id"], empty["run_id"]);

    // both runs are kept, each under its own run
    let (_, history) = call(
        graph.clone(),
        Method::GET,
        "/accounting-standards/organizations/org-1/compliance/history",
        None,
    )
    .await;
    let runs: std::collections::BTreeSet<String> = history
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["run_id"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(runs.len(), 2, "{history}");

    // a status nobody defined is refused by name
    let (status, odd) = call(
        graph,
        Method::POST,
        path,
        Some(json!({"standard_type": "ifrs", "validation_results": [{"code": first, "status": "probably"}]})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{odd}");
}

/// A Book with a sale of 150.00 and a cost of 40.00 posted, the cost account left unmapped.
fn a_trading_book() -> Arc<MemoryGraph> {
    let graph = Arc::new(MemoryGraph::new());
    let scope = store::BookScope::new("user-1", "book-1");
    accounting::chart::seed_opening_chart(graph.as_ref(), &scope, "business").expect("a chart");
    for (reference, debit, credit, amount) in [
        ("S-1", "1000", "4000", "150.00"),
        ("C-1", "5000", "1000", "40.00"),
    ] {
        accounting::ledger_book::create_entry(
            graph.as_ref(),
            &scope,
            &json!({"entry_date": "2026-03-01", "description": reference, "reference_number": reference,
                    "source_module": "Manual", "status": "posted", "created_at": "2026-03-01T09:00:00",
                    "lines": [{"account_number": debit, "debit": amount, "credit": "0.00"},
                              {"account_number": credit, "debit": "0.00", "credit": amount}]}),
        )
        .expect("posted");
    }
    graph
}

async fn map(graph: &Arc<MemoryGraph>, account: &str, line: &str) {
    let (status, body) = call(
        Arc::clone(graph),
        Method::POST,
        "/accounting-standards/standards/ifrs/account-mapping",
        Some(json!({"account_code": account, "mapped_to": line})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

async fn prepare(graph: &Arc<MemoryGraph>, extra: Value) -> Value {
    let mut payload = json!({"report_type": "balance_sheet", "ifrs_standard": "IAS1", "organization_id": "org-1",
                             "period": "2026", "reporting_date": "2026-12-31"});
    if let (Some(into), Some(more)) = (payload.as_object_mut(), extra.as_object()) {
        into.extend(more.clone());
    }
    let (status, body) = call(
        Arc::clone(graph),
        Method::POST,
        "/ifrs-reporting/reports/prepare",
        Some(payload),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

#[tokio::test]
async fn unmapped_accounts_are_visible_and_block_approval() {
    let graph = a_trading_book();
    map(&graph, "1000", "Cash").await;
    map(&graph, "4000", "Revenue").await;
    let report = prepare(&graph, json!({})).await;
    assert_eq!(
        report["unmapped_accounts"][0]["account"],
        json!("5000"),
        "{report}"
    );
    let id = report["id"].as_str().expect("an id").to_string();
    let (status, body) = call(
        Arc::clone(&graph),
        Method::PUT,
        &format!("/ifrs-reporting/reports/{id}/approve"),
        Some(json!({"approved_by": "reviewer-1"})),
    )
    .await;
    assert!(
        status.is_client_error(),
        "a report with an unmapped account is not approved: {status} {body}"
    );
}

#[tokio::test]
async fn translated_report_drills_back_to_the_same_functional_postings() {
    let graph = a_trading_book();
    for (account, line) in [
        ("1000", "Cash"),
        ("4000", "Revenue"),
        ("5000", "Cost of sales"),
    ] {
        map(&graph, account, line).await;
    }
    let plain = prepare(&graph, json!({})).await;
    let shown = prepare(
        &graph,
        json!({"presentation_currency": "ZAR", "translation_rate": "18.5"}),
    )
    .await;
    let mut entries = Vec::new();
    for report in [&plain, &shown] {
        let id = report["id"].as_str().expect("an id");
        let (status, body) = call(
            Arc::clone(&graph),
            Method::GET,
            &format!("/ifrs-reporting/reports/{id}/lines/Cash"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        entries.push(body["entries"].clone());
    }
    assert_eq!(entries[0], entries[1]);
    assert_eq!(entries[0].as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn an_approved_report_exports_its_framework_and_reviewer() {
    let graph = a_trading_book();
    for (account, line) in [
        ("1000", "Cash"),
        ("4000", "Revenue"),
        ("5000", "Cost of sales"),
    ] {
        map(&graph, account, line).await;
    }
    let report = prepare(&graph, json!({})).await;
    let id = report["id"].as_str().expect("an id").to_string();
    let (status, body) = call(
        Arc::clone(&graph),
        Method::PUT,
        &format!("/ifrs-reporting/reports/{id}/approve"),
        Some(json!({"approved_by": "reviewer-1", "revision": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, export) = call(
        graph,
        Method::GET,
        &format!("/ifrs-reporting/reports/{id}/export"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{export}");
    assert_eq!(export["approved_by"], json!("reviewer-1"));
    assert_eq!(export["framework"]["standard_type"], json!("ifrs"));
    assert_eq!(
        export["coverage"],
        json!("not validated by a checked fixture")
    );
}
