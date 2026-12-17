# GET: get_creditors

**Family:** payables. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_creditors](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17770). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. Source call references: payables::purchases_ledger::list_creditors. 

## Registered routes

- `GET /creditors` in service root; [registration line 18830](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18830).

## Preservation and authority

Payables owns obligation administration and qualified projections; actual settlement observation and Ledger commitment have separate evidence.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs) is context only, not evidence this route ran or passed.
