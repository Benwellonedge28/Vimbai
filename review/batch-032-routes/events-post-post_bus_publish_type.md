# POST: post_bus_publish_type

**Family:** events. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_bus_publish_type](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14737). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: events::events::publish_by_type. 

## Registered routes

- `POST /bus/events/:event_type/publish` in service root; [registration line 18459](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18459).
- `POST /message-bus/events/:event_type/publish` in service root; [registration line 18479](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18479).

## Preservation and authority

Events owns stored events and transport evidence. Originating domain acceptance, append, broker deliverability, recipient ack and target application require separate witnesses. Qualify scoped origin and event schema; do not infer consumer receipt or exactly-once application from returned event identity.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/event_bus_http.rs) is context only, not evidence this route ran or passed.
