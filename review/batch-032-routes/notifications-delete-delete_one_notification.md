# DELETE: delete_one_notification

**Family:** notifications. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_one_notification](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12172). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: notifications::notifications::delete_notification. 

## Registered routes

- `DELETE /notifications/:id` in service root; [registration line 18110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18110).
- `DELETE /notifications/notifications/:id` in service root; [registration line 20167](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20167).

## Preservation and authority

Notifications owns inbox entries, preferences, scoped dispatch and independent delivery evidence. A persisted row with channel or sent-shaped status does not certify external delivery.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/notifications_http.rs) is context only, not evidence this route ran or passed.
