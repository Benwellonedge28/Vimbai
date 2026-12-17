# GET: get_alert_stats

**Family:** alerts. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_alert_stats](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12018). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. 

## Registered routes

- `GET /alerts/stats` in service root; [registration line 18087](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18087).
- `GET /stats` in service root; [registration line 18089](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18089).

## Preservation and authority

Alerts owns scoped signal, matching rule and lifecycle observation. A match, acknowledgement, dismissal or resolution does not verify the underlying fact or perform a business remediation. Counters distinguish qualified originating signals, matched alerts and actual delivery. Report coverage and exact time window.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/alerts_http.rs) is context only, not evidence this route ran or passed.
