# GET: get_bus_health

**Family:** events. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_bus_health](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14871). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. Source call references: events::events::health. 

## Registered routes

- `GET /bus/health` in service root; [registration line 18454](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18454).

## Preservation and authority

Events owns stored events and transport evidence. Originating domain acceptance, append, broker deliverability, recipient ack and target application require separate witnesses. Distinguish local store, relay and consumer evidence. A legacy health shape or empty queue cannot certify live distributed delivery.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/event_bus_http.rs) is context only, not evidence this route ran or passed.
