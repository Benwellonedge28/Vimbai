//! The way from the GraphQL door to the engine's own addresses.
//!
//! Each field becomes a request to the address a client could call itself, with the caller's own headers. So the checks of
//! that address hold here as well: who is asking, which Book, and whether the Book protects its journal. The gate in front
//! of `/graphql` has already asked whether the caller may open the Book.

use axum::body::Body;
use axum::extract::Request;
use axum::http::{header, HeaderMap};
use axum::Router;
use common::Money;
use integrations::graphql::{Answered, Call, Engine};
use serde_json::Value;
use tower::ServiceExt;

use crate::records::{scope_of, GraphHandle};

/// The most one address may answer here, so that one query cannot fill the machine's memory.
const LARGEST_ANSWER: usize = 64 * 1024 * 1024;

/// The engine, asked with the headers of whoever called the door.
pub struct Caller {
    graph: GraphHandle,
    /// Only the addresses this door uses.
    addresses: Router,
    headers: HeaderMap,
}

impl Caller {
    pub fn new(graph: GraphHandle, addresses: Router, headers: &HeaderMap) -> Self {
        let mut headers = headers.clone();
        // these describe the query that came in, not the requests made from it
        for own in [
            header::CONTENT_LENGTH,
            header::CONTENT_TYPE,
            header::TRANSFER_ENCODING,
        ] {
            headers.remove(own);
        }
        Self {
            graph,
            addresses,
            headers,
        }
    }

    async fn ask(&self, call: Call) -> Result<Value, String> {
        let unmade = || "the request could not be made".to_string();
        let mut address = url::Url::parse("http://engine/").map_err(|_| unmade())?;
        address
            .path_segments_mut()
            .map_err(|()| unmade())?
            .clear()
            .extend(&call.path);
        if !call.query.is_empty() {
            address.query_pairs_mut().extend_pairs(&call.query);
        }
        let mut uri = address.path().to_string();
        if let Some(query) = address.query() {
            uri = format!("{uri}?{query}");
        }
        let mut request = Request::builder().method(call.method).uri(uri);
        if let Some(headers) = request.headers_mut() {
            headers.extend(self.headers.clone());
        }
        let request = if call.body.is_null() {
            request.body(Body::empty())
        } else {
            request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(call.body.to_string()))
        }
        .map_err(|_| unmade())?;

        let Ok(response) = self.addresses.clone().oneshot(request).await;
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), LARGEST_ANSWER)
            .await
            .map_err(|_| "the answer is too large: ask for fewer rows or a shorter period")?;
        let answer: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if status.is_success() {
            return Ok(answer);
        }
        Err(answer
            .get("error")
            .or_else(|| answer.get("detail"))
            .and_then(Value::as_str)
            .map_or_else(|| format!("the engine answered {status}"), str::to_string))
    }
}

impl Engine for Caller {
    fn call(&self, call: Call) -> Answered<'_> {
        Box::pin(self.ask(call))
    }

    fn rate(&self, from: &str, to: &str) -> Result<Option<Money>, String> {
        match scope_of(&self.headers) {
            Ok(scope) => banking::currency::rate_now(self.graph.as_ref(), &scope, from, to)
                .map_err(|why| why.to_string()),
            // whoever names no Book has no rates, but one money is always worth itself
            Err(_) if from == to => Ok(Some(Money::from_i64(1))),
            Err(_) => Ok(None),
        }
    }
}
