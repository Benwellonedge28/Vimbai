//! Stock by quantity on HTTP. The rules are in `vimbai_inventory`; this file only carries what was asked to it.
#![forbid(unsafe_code)]

use axum::{
    extract::{Path, RawQuery, State},
    http::HeaderMap,
    response::Response,
    routing::{get, post, put},
    Json, Router,
};
use common::clock::unix_microseconds;
use inventory::items::inventory_item;
use inventory::measurements::base_unit_reference;
use inventory::movements::{self, movement};
use serde_json::Value;
use store::{BookScope, Graph, StoreError};

use crate::records::{answer, query_object, scope_of, GraphHandle, GraphState};
use crate::today;

/// Microseconds since 1970.
fn now() -> Result<i64, StoreError> {
    unix_microseconds().ok_or_else(|| StoreError::Graph("the clock cannot be read".into()))
}

fn through(
    graph: &GraphHandle,
    headers: &HeaderMap,
    ask: impl FnOnce(&(dyn Graph + Send + Sync), &BookScope) -> Result<Value, StoreError>,
) -> Response {
    match scope_of(headers) {
        Ok(scope) => answer(ask(graph.as_ref(), &scope)),
        Err(refusal) => *refusal,
    }
}

async fn units(RawQuery(query): RawQuery) -> Response {
    answer(base_unit_reference::units(&query_object(query.as_deref())))
}

async fn list_items(State(graph): GraphState, headers: HeaderMap) -> Response {
    through(&graph, &headers, |graph, scope| {
        inventory_item::list(graph, scope)
    })
}

async fn add_item(
    State(graph): GraphState,
    headers: HeaderMap,
    Json(asked): Json<Value>,
) -> Response {
    through(&graph, &headers, |graph, scope| {
        inventory_item::add(graph, scope, &asked, now()?)
    })
}

async fn get_item(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(code): Path<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let query = query_object(query.as_deref());
    through(&graph, &headers, |graph, scope| {
        inventory_item::one(graph, scope, &code, &query)
    })
}

async fn put_package(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(asked): Json<Value>,
) -> Response {
    through(&graph, &headers, |graph, scope| {
        inventory_item::repack(graph, scope, &code, &asked, now()?)
    })
}

async fn list_movements(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Response {
    through(&graph, &headers, |graph, scope| {
        movement::list(graph, scope, &code)
    })
}

async fn record_movement(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(asked): Json<Value>,
) -> Response {
    through(&graph, &headers, |graph, scope| {
        movement::record(graph, scope, &code, &asked, &today(), now()?)
    })
}

async fn take_back(
    State(graph): GraphState,
    headers: HeaderMap,
    Path((code, id)): Path<(String, String)>,
    Json(asked): Json<Value>,
) -> Response {
    through(&graph, &headers, |graph, scope| {
        movements::take_back(graph, scope, &code, &id, &asked, &today(), now()?)
    })
}

/// Every address of the stock register.
pub fn router(graph: GraphHandle) -> Router {
    Router::new()
        .route("/inventory/units", get(units))
        .route("/inventory/items", get(list_items).post(add_item))
        .route("/inventory/items/:code", get(get_item))
        .route("/inventory/items/:code/packages", put(put_package))
        .route(
            "/inventory/items/:code/movements",
            get(list_movements).post(record_movement),
        )
        .route(
            "/inventory/items/:code/movements/:movement_id/take-back",
            post(take_back),
        )
        .with_state(graph)
}
