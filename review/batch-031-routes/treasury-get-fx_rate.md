# GET: fx_rate

**Family:** treasury. **Status:** Proposed / NotRun.  
**Pinned handler:** [fx_rate](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1700). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path. 

## Registered routes

- `GET /foreign-exchange/rates/:currency` in records subtree; [registration line 9663](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9663).
- `GET /records/foreign-exchange/rates/:currency` in records subtree; [registration line 10031](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L10031).

## Preservation and authority

Treasury owns authorized scoped observations, position and policy interpretation. No custody, transfer, trading, securities purchase or financial effect inferred. Fixed-table and estimated quotes remain explicitly distinct from qualified market data. Confirm exact direction, quote source/time, currency and approved quantization.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/treasury_analytics_http.rs) is context only, not evidence this route ran or passed.
