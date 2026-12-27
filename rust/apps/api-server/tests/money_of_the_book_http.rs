#![forbid(unsafe_code)]
//! A Book in money without cents and a Book in money with three decimal places, over HTTP: raise an invoice, post it, be paid.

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
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .header("x-user-id", "user-1");
        if !self.id.is_empty() {
            request = request.header("x-book-id", &self.id);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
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

    async fn open(currency: &str) -> Self {
        let mut book = Self {
            router: vimbai_api::records::router(Arc::new(MemoryGraph::new())),
            id: String::new(),
        };
        let opened = book
            .post(
                "/books",
                json!({"name": "The Shop", "tier": "business", "currency": currency}),
            )
            .await;
        book.id = opened["book"]["id"].as_str().expect("an id").to_string();
        book.post(
            "/customers",
            json!({"customer_id": "ACME-1", "customer_name": "Acme"}),
        )
        .await;
        book
    }

    fn invoice(total: &str) -> Value {
        json!({"invoice_number": "INV-1", "customer_id": "ACME-1", "invoice_date": "2026-12-01",
               "due_date": "2026-12-31", "total_amount": total,
               "items": [{"description": "Rice", "quantity": 1, "amount": total}]})
    }

    /// The invoice, its entry in the sales journal and its payment, all for the same exact figure.
    async fn sells(&self, total: &str, shown: &str) {
        let raised = self.post("/invoices", Self::invoice(total)).await;
        assert_eq!(raised["amount_due"], json!(shown));

        self.post(
            "/accounting/sales-journal",
            json!({"invoice_number": "INV-1", "customer_id": "ACME-1", "entry_date": "2026-12-01",
                   "total_amount": total, "tax_amount": "0"}),
        )
        .await;
        let report = "/accounting/income-statement?start_date=2026-12-01&end_date=2026-12-31";
        let (status, statement) = self.call(Method::GET, report, json!({})).await;
        assert_eq!(status, StatusCode::OK, "{statement}");
        assert_eq!(statement["net_income"], json!(shown), "{statement}");

        let paid = self
            .post(
                "/invoices/INV-1/record-payment",
                json!({"payment_amount": total}),
            )
            .await;
        assert_eq!(paid["outstanding"], json!("0.000000"), "{paid}");
    }
}

#[tokio::test]
async fn a_book_in_yen_sells_in_whole_yen() {
    let book = Book::open("JPY").await;
    let (status, why) = book
        .call(Method::POST, "/invoices", Book::invoice("15735.50"))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    assert!(
        why.to_string().contains("JPY has no decimal places"),
        "{why}"
    );
    book.sells("15735", "15735.000000").await;
}

#[tokio::test]
async fn a_book_in_dinars_sells_to_the_third_decimal_place() {
    let book = Book::open("kwd").await;
    book.sells("1234567890123.456", "1234567890123.456000")
        .await;
}

#[tokio::test]
async fn a_book_is_not_opened_in_money_nobody_knows() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let nobody = Book {
        router,
        id: String::new(),
    };
    let asked = json!({"name": "The Shop", "tier": "business", "currency": "QQQ"});
    let (status, why) = nobody.call(Method::POST, "/books", asked).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    let (_, books) = nobody.call(Method::GET, "/books", json!({})).await;
    assert!(!books.to_string().contains("The Shop"), "{books}");
}

#[tokio::test]
async fn the_catalogue_says_which_money_has_ended() {
    let book = Book::open("USD").await;
    let (status, list) = book
        .call(Method::GET, "/currencies/catalogue", json!({}))
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let rows = list["currencies"].as_array().expect("rows");
    assert_eq!(list["count"], json!(rows.len()));
    let of = |code: &str| rows.iter().find(|row| row["code"] == code).expect("a row");
    assert_eq!(of("BGN")["replaced_by"], json!("EUR"));
    assert_eq!(of("BGN")["in_use"], json!(false));
    assert_eq!(of("XCG")["in_use"], json!(true));
}
