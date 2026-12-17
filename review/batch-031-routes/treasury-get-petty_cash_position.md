# GET: petty_cash_position

**Family:** treasury. **Status:** Proposed / NotRun.  
**Pinned handler:** [petty_cash_position](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1974). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. 

## Registered routes

- `GET /petty-cash/reports/cash-position` in records subtree; [registration line 9714](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9714).
- `GET /records/petty-cash/reports/cash-position` in records subtree; [registration line 10082](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L10082).

## Preservation and authority

Treasury owns authorized scoped observations, position and policy interpretation. No custody, transfer, trading, securities purchase or financial effect inferred. Distinguish independently observed position from derived/forecast state. Basis, cut, exact currency and evidence coverage are mandatory for qualification.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/treasury_analytics_http.rs) is context only, not evidence this route ran or passed.
