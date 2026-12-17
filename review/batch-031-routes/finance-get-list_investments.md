# GET: list_investments

**Family:** finance. **Status:** Proposed / NotRun.  
**Pinned handler:** [list_investments](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L6444). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. 

## Registered routes

- `GET /initial-investment/list` in service root; [registration line 19026](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19026).
- `GET /records/initial-investment/list` in service root; [registration line 19223](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19223).

## Preservation and authority

Finance supplies observations, analytical projections and trade-document evidence. No custody, transaction execution, securities order, external settlement or Ledger receipt is inferred. Track source and assumptions, distinguishing hypothetical allowance from Taxation determination and actual purchase record.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/continue_shutdown_http.rs) is context only, not evidence this route ran or passed.
