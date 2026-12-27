#![forbid(unsafe_code)]
//! The working days of a Book, over HTTP: say the week and the holidays, then ask about a day.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/working-days";

async fn call(router: &axum::Router, method: Method, path: &str, body: Value) -> (u16, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", "book-1")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    let answer = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status.as_u16(), answer)
}

#[tokio::test]
async fn a_business_says_which_days_it_works_and_asks_about_a_day() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let ask = |path: String| {
        let router = router.clone();
        async move { call(&router, Method::GET, &path, Value::Null).await }
    };
    let send = |path: String, body: Value| {
        let router = router.clone();
        async move { call(&router, Method::POST, &path, body).await }
    };
    let on = |day: &str| format!("{ROOT}/day?date={day}");

    // nothing is taken for granted
    let (status, answer) = ask(ROOT.into()).await;
    assert_eq!((status, &answer["week"]), (200, &Value::Null), "{answer}");
    let (status, answer) = ask(on("2027-04-18")).await;
    assert_eq!((status, &answer["working"]), (200, &Value::Null));
    assert_eq!(
        answer["why"],
        json!("This Book has not said which days it works.")
    );

    let days = json!({"days": ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"]});
    let (status, answer) = send(ROOT.into(), days).await;
    assert_eq!(status, 200, "{answer}");
    let holiday = json!({"name": "Independence Day", "rule": "each_year", "month": 4, "day": 18, "moved": "from_sunday"});
    let (status, answer) = send(format!("{ROOT}/holidays"), holiday.clone()).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(send(format!("{ROOT}/holidays"), holiday).await.0, 409);
    let id = answer["rules"][0]["id"].as_str().unwrap().to_owned();

    // 18 April 2027 is a Sunday
    let (_, answer) = ask(format!("{ROOT}?year=2027")).await;
    let dates: Vec<_> = answer["holidays"].as_array().unwrap().iter().collect();
    assert_eq!(dates.len(), 2);
    assert_eq!(dates[1]["date"], json!("2027-04-19"));
    assert_eq!(dates[1]["moved_from"], json!("2027-04-18"));

    let (_, answer) = ask(format!("{}&working_days=2", on("2027-04-19"))).await;
    assert_eq!(answer["working"], json!(false));
    assert_eq!(
        answer["why"],
        json!("Independence Day, moved from 2027-04-18")
    );
    assert_eq!(answer["next_working_day"], json!("2027-04-20"));
    assert_eq!(answer["previous_working_day"], json!("2027-04-16"));
    assert_eq!(answer["after_working_days"], json!("2027-04-21"));

    let open = json!({"date": "2027-04-24", "name": "Stock-taking"});
    assert_eq!(send(format!("{ROOT}/open-days"), open).await.0, 200);
    let (_, answer) = ask(on("2027-04-24")).await;
    assert_eq!(
        (&answer["working"], &answer["why"]),
        (&json!(true), &json!("Stock-taking"))
    );

    let gone = format!("{ROOT}/{id}");
    let (status, answer) = call(&router, Method::DELETE, &gone, Value::Null).await;
    assert_eq!((status, &answer["holidays"]), (200, &json!([])));
    assert_eq!(
        call(&router, Method::DELETE, &gone, Value::Null).await.0,
        404
    );
    let (_, answer) = ask(on("2027-04-19")).await;
    assert_eq!(answer["working"], json!(true));

    for (path, wrong) in [
        (ROOT.to_owned(), json!({"days": []})),
        (
            format!("{ROOT}/holidays"),
            json!({"name": "A", "rule": "moon"}),
        ),
        (format!("{ROOT}/open-days"), json!({"date": "tomorrow"})),
    ] {
        assert_eq!(send(path, wrong).await.0, 422);
    }
    assert_eq!(ask(format!("{ROOT}?year=x")).await.0, 422);
    assert_eq!(ask(on("2027-02-30")).await.0, 422);
}
