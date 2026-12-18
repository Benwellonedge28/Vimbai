# POST: post_notification_template_send

**Family:** notifications. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_notification_template_send](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12269). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: notifications::notifications::send_from_template. 

## Registered routes

- `POST /notification-templates/:name/send` in service root; [registration line 18125](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18125).
- `POST /notifications/templates/:name/send` in service root; [registration line 20188](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20188).

## Preservation and authority

Notifications owns inbox entries, preferences, scoped dispatch and independent delivery evidence. A persisted row with channel or sent-shaped status does not certify external delivery. Pin template revision, admitted purpose and audience before rendering. A generated message is not sent by rendering or staging alone.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/notifications_http.rs) is context only, not evidence this route ran or passed.
