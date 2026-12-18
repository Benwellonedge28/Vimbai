# GET: get_pos_metrics

**Family:** pos. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_pos_metrics](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12894). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. Source call references: pos::pos_metrics. 

## Registered routes

- `GET /pos-metrics` in service root; [registration line 18180](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18180).
- `GET /pos-integration/metrics` in service root; [registration line 18224](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18224).

## Preservation and authority

POS records and syncs observations only. Track device incarnation, source identity and exact typed source amounts; never imply payment initiation, reconciliation or posting automatically. Keep observation counts, routing and owner-accepted effects separate; independent scope/time and source completeness are required.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/pos_integration_http.rs) is context only, not evidence this route ran or passed.
