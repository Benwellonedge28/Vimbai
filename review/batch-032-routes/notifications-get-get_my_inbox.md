# GET: get_my_inbox

**Family:** notifications. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_my_inbox](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19892). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. Source call references: notifications::notifications::inbox_of. 

## Registered routes

- `GET /notifications/notifications` in service root; [registration line 20159](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20159).

## Preservation and authority

Notifications owns inbox entries, preferences, scoped dispatch and independent delivery evidence. A persisted row with channel or sent-shaped status does not certify external delivery. Read only the authorised recipient's qualified inbox. Read state, inbox record existence and provider delivery are distinct.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/notifications_http.rs) is context only, not evidence this route ran or passed.
