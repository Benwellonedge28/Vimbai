#![forbid(unsafe_code)]
//! A financial year that does not start in January, over HTTP: trade, close the months, close the year, read the balance sheet.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

struct Book {
    router: axum::Router,
    id: String,
}

impl Book {
    async fn call(&self, method: Method, path: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .header("x-user-id", "user-1")
            .header("x-book-id", &self.id)
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn post(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.call(Method::POST, path, body).await;
        assert!(status.is_success(), "{path}: {status} {answer}");
        answer
    }

    async fn sale(&self, day: &str, amount: &str) {
        let lines = json!([
            {"account_number": "1010", "debit": amount, "credit": "0"},
            {"account_number": "4000", "debit": "0", "credit": amount},
        ]);
        let entry =
            json!({"entry_date": day, "description": "Sale", "status": "posted", "lines": lines});
        self.post("/accounting/journal-entries", entry).await;
    }

    async fn equity(&self, day: &str) -> Vec<(String, String)> {
        let path = format!("/accounting/balance-sheet?as_of_date={day}");
        let (status, sheet) = self.call(Method::GET, &path, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{sheet}");
        assert_eq!(sheet["total_assets"], sheet["total_liabilities_equity"]);
        let rows = sheet["equity"].as_array().unwrap().iter();
        rows.map(|row| {
            (
                row["category"].as_str().unwrap().into(),
                row["amount"].as_str().unwrap().into(),
            )
        })
        .filter(|(_, amount): &(String, String)| amount != "0.000000")
        .collect()
    }
}

#[tokio::test]
async fn a_year_from_july_to_june_is_traded_closed_and_reported() {
    let mut book = Book {
        router: vimbai_api::records::router(Arc::new(MemoryGraph::new())),
        id: "none".into(),
    };
    let opened = json!({"name": "The Shop", "tier": "business", "currency": "USD"});
    book.id = book.post("/books", opened).await["book"]["id"]
        .as_str()
        .expect("an id")
        .into();
    let year = book
        .post("/accounting/financial-year", json!({"first_month": 7}))
        .await;
    assert_eq!(year["first_month"], json!(7));
    // the last day of one year, two days of the next, and the first day of the one after
    for (day, amount) in [
        ("2025-06-30", "5"),
        ("2025-07-01", "100"),
        ("2026-06-30", "20"),
        ("2026-07-01", "7"),
    ] {
        book.sale(day, amount).await;
    }
    let open = (
        String::from("Profit of earlier years not closed yet"),
        String::from("125.000000"),
    );
    let now = (
        String::from("Profit so far this year"),
        String::from("7.000000"),
    );
    assert_eq!(book.equity("2026-07-31").await, [open, now.clone()]);

    let (status, refused) = book
        .call(
            Method::POST,
            "/accounting/year-end-close",
            json!({"year": "2026"}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(refused.to_string().contains("2025-07"), "{refused}");
    for month in [
        "2025-07", "2025-08", "2025-09", "2025-10", "2025-11", "2025-12", "2026-01", "2026-02",
        "2026-03", "2026-04", "2026-05", "2026-06",
    ] {
        let close = json!({"period": month, "closes_on": "2026-07-05"});
        book.post("/accounting/closed-periods", close).await;
    }
    let closed = book
        .post("/accounting/year-end-close", json!({"year": "2026"}))
        .await;
    assert_eq!(closed["profit"], json!("120.000000"));
    assert_eq!(closed["entry_date"], json!("2026-07-01"));
    assert_eq!(
        (&closed["first_day"], &closed["last_day"]),
        (&json!("2025-07-01"), &json!("2026-06-30"))
    );

    let before = (
        String::from("Profit of earlier years not closed yet"),
        String::from("5.000000"),
    );
    let equity = book.equity("2026-07-31").await;
    assert_eq!(equity.len(), 3, "{equity:?}");
    assert!(equity.iter().any(|(_, amount)| amount == "120.000000"));
    assert!(
        equity.contains(&before) && equity.contains(&now),
        "{equity:?}"
    );

    // a closed year keeps its days, and later years may be different
    let (status, _) = book
        .call(
            Method::POST,
            "/accounting/financial-year",
            json!({"first_month": 1}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let change = json!({"first_month": 1, "starts": "2027-01", "days_between": "short_year"});
    book.post("/accounting/financial-year", change).await;
    let path = "/accounting/financial-year?date=2026-10-10";
    let (_, short) = book.call(Method::GET, path, Value::Null).await;
    assert_eq!(short["year"]["length"], json!("short"));
    assert_eq!(short["year"]["last_day"], json!("2026-12-31"));
    let (_, listed) = book
        .call(Method::GET, "/accounting/year-end-close", Value::Null)
        .await;
    assert_eq!(listed[0]["months_reopened_since"], json!([]));
}
