# DELETE: put_alert_rule_delete

**Family:** alerts. **Status:** Proposed / NotRun.  
**Pinned handler:** [put_alert_rule_delete](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11957). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. 

## Registered routes

- `DELETE /rules/:rule_id` in service root; [registration line 18099](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18099).

## Preservation and authority

Alerts owns scoped signal, matching rule and lifecycle observation. A match, acknowledgement, dismissal or resolution does not verify the underlying fact or perform a business remediation. Keep versioned rules and policy evaluation separate from effects; deactivation applies prospectively and preserves prior findings.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/alerts_http.rs) is context only, not evidence this route ran or passed.
