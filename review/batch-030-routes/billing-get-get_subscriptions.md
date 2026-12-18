# GET: get_subscriptions

**Family:** billing. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_subscriptions](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11093). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: invoicing::billing::subscriptions_for_company. 

## Registered routes

- `GET /subscriptions/:company` in service root; [registration line 18048](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18048).

## Preservation and authority

Treat plans, subscriptions and upgrade estimates as scoped metadata and inert estimates where applicable. No money is collected, transferred or guaranteed by these contracts.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/billing_http.rs) is context only, not evidence this route ran or passed.
