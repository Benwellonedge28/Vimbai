//! Authenticate and authorise terminal Book device quarantine.

use axum::{
    extract::State,
    http::{header::CACHE_CONTROL, HeaderMap, HeaderValue},
    response::Response,
    Extension, Json,
};
use serde_json::Value;
use store::StoreError;

use crate::{
    journal_trust::{self, JournalMode},
    journal_workflow::trusted_recovery_admission,
    records::{answer, GraphHandle},
};

pub(crate) async fn quarantine(
    State(graph): State<GraphHandle>,
    mode: Option<Extension<JournalMode>>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let mode = mode
        .map(|Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book));
    let trust = match mode {
        Ok(JournalMode::Protected(trust)) => trust,
        Ok(JournalMode::Legacy) => {
            return answer(Err(StoreError::Forbidden(
                "Device quarantine requires signed Book protection".into(),
            )));
        }
        Err(error) => return answer(Err(error)),
    };
    let (context, key) = match trusted_recovery_admission(&graph, &headers, book) {
        Ok(admitted) => admitted,
        Err(response) => return *response,
    };
    let mut response = answer((|| {
        let authority = trust.load(graph.as_ref(), &context)?;
        security_services::quarantine::devices::quarantine(
            graph.as_ref(),
            &context,
            &authority,
            &payload,
            trust.evaluation_budget,
            key,
        )
    })());
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
