# PUT: put_alert_rule

**Family:** alerts. **Status:** Proposed / NotRun.  
**Pinned handler:** [put_alert_rule](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11937). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. 

## Registered routes

- `PUT /rules/:rule_id` in service root; [registration line 18099](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18099).

## Preservation and authority

Alerts owns scoped signal, matching rule and lifecycle observation. A match, acknowledgement, dismissal or resolution does not verify the underlying fact or perform a business remediation. Keep versioned rules and policy evaluation separate from effects; deactivation applies prospectively and preserves prior findings.

## Acceptance

Check expected version and current scope for a conditional record change, or verify read-like behavior if applicable. Preserve rejected and outcome-unknown results without guessing a commit. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/alerts_http.rs) is context only, not evidence this route ran or passed.
