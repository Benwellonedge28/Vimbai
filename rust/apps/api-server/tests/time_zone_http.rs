#![forbid(unsafe_code)]
//! The clock of a Book and the other calendars, over HTTP.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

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
async fn today_is_the_day_where_the_business_is() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, before) = call(&router, Method::GET, "/accounting/time-zone", Value::Null).await;
    assert_eq!(
        (status, &before["time_zone"]),
        (200, &Value::Null),
        "{before}"
    );

    // these two are 25 hours apart, so their days always differ
    let mut days = Vec::new();
    for zone in ["Pacific/Kiritimati", "Pacific/Pago_Pago"] {
        let asked = json!({"time_zone": zone});
        let (status, held) = call(&router, Method::POST, "/accounting/time-zone", asked).await;
        assert_eq!((status, &held["time_zone"]), (200, &json!(zone)), "{held}");
        let (_, day) = call(
            &router,
            Method::GET,
            "/accounting/calendars/day",
            Value::Null,
        )
        .await;
        assert_eq!(day["date"], held["date"]);
        days.push(day["date"].clone());
    }
    assert_ne!(days[0], days[1]);

    let wrong = json!({"time_zone": "Harare"});
    let (status, _) = call(&router, Method::POST, "/accounting/time-zone", wrong).await;
    assert_eq!(status, 422);
    let (status, all) = call(&router, Method::GET, "/accounting/time-zones", Value::Null).await;
    assert_eq!(status, 200);
    assert!(all["time_zones"].as_array().unwrap().len() > 540);
}

#[tokio::test]
async fn a_holiday_can_follow_another_calendar() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, all) = call(&router, Method::GET, "/accounting/calendars", Value::Null).await;
    assert_eq!(
        (status, all["calendars"].as_array().unwrap().len()),
        (200, 10)
    );
    let path = "/accounting/calendars/day?calendar=ethiopian&year=2020&month=1&day=1";
    let (_, found) = call(&router, Method::GET, path, Value::Null).await;
    assert_eq!(found["date"], "2027-09-12", "{found}");

    let root = "/accounting/working-days";
    let week = json!({"days": ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"]});
    call(&router, Method::POST, root, week).await;
    let holidays = "/accounting/working-days/holidays";
    let eid = json!({
        "name": "Eid al-Fitr", "rule": "other_calendar", "calendar": "umm_al_qura",
        "month": 10, "day": 1,
    });
    let (status, answer) = call(&router, Method::POST, holidays, eid).await;
    assert_eq!(status, 200, "{answer}");
    let of_2027 = "/accounting/working-days?year=2027";
    let (_, held) = call(&router, Method::GET, of_2027, Value::Null).await;
    assert_eq!(held["holidays"][0]["date"], "2027-03-09", "{held}");
    assert_eq!(held["holidays"][0]["can_differ"], true);
    let day = "/accounting/working-days/day?date=2027-03-09";
    let (_, asked) = call(&router, Method::GET, day, Value::Null).await;
    assert_eq!(asked["why"], "Eid al-Fitr, expected", "{asked}");

    // the day is announced
    let once = json!({"name": "Eid al-Fitr", "rule": "once", "date": "2027-03-10"});
    let (status, _) = call(&router, Method::POST, holidays, once).await;
    assert_eq!(status, 200);
    let (_, held) = call(&router, Method::GET, of_2027, Value::Null).await;
    let kept = held["holidays"].as_array().unwrap();
    assert_eq!((kept.len(), &kept[0]["date"]), (1, &json!("2027-03-10")));

    for wrong in [
        json!({"name": "x", "rule": "other_calendar", "calendar": "mayan", "month": 1, "day": 1}),
        json!({"name": "x", "rule": "other_calendar", "calendar": "islamic", "month": 1, "day": 31}),
    ] {
        let (status, _) = call(&router, Method::POST, holidays, wrong).await;
        assert_eq!(status, 422);
    }
}
