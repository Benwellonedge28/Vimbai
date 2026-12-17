# GET: list_replenishment_requests

**Family:** treasury. **Status:** Proposed / NotRun.  
**Pinned handler:** [list_replenishment_requests](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1922). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /petty-cash/replenishments` in records subtree; [registration line 9702](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9702).
- `GET /records/petty-cash/replenishments` in records subtree; [registration line 10070](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L10070).

## Preservation and authority

Treasury owns authorized scoped observations, position and policy interpretation. No custody, transfer, trading, securities purchase or financial effect inferred. Request and approval refer to the precise expected fund revision; actual recognized replenishment requires separate owner proof.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/treasury_analytics_http.rs) is context only, not evidence this route ran or passed.
