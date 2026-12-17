# POST: post_alert_rule

**Family:** alerts. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_alert_rule](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11890). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. 

## Registered routes

- `POST /rules` in service root; [registration line 18098](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18098).

## Preservation and authority

Alerts owns scoped signal, matching rule and lifecycle observation. A match, acknowledgement, dismissal or resolution does not verify the underlying fact or perform a business remediation. Keep versioned rules and policy evaluation separate from effects; deactivation applies prospectively and preserves prior findings.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/alerts_http.rs) is context only, not evidence this route ran or passed.
