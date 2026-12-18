# GET: get_notification_preferences

**Family:** notifications. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_notification_preferences](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12226). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: notifications::notifications::preferences_of. 

## Registered routes

- `GET /preferences/:user_id` in service root; [registration line 18116](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18116).
- `GET /notifications/preferences/:user_id` in service root; [registration line 20179](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20179).

## Preservation and authority

Notifications owns inbox entries, preferences, scoped dispatch and independent delivery evidence. A persisted row with channel or sent-shaped status does not certify external delivery. Bind versioned recipient rules and time basis (including quiet hours). Storing preferences is not proof provider delivery enforced them.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/notifications_http.rs) is context only, not evidence this route ran or passed.
