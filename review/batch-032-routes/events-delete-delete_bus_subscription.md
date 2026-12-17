# DELETE: delete_bus_subscription

**Family:** events. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_bus_subscription](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14843). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: events::events::delete_subscription. 

## Registered routes

- `DELETE /bus/event-subscriptions/:id` in service root; [registration line 18466](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18466).
- `DELETE /message-bus/subscriptions/:id` in service root; [registration line 18495](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18495).

## Preservation and authority

Events owns stored events and transport evidence. Originating domain acceptance, append, broker deliverability, recipient ack and target application require separate witnesses. Keep notification eligibility and event ownership separate. Recheck current audience at disclosure and treat delete as stopping future eligibility, not rewriting prior events.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/event_bus_http.rs) is context only, not evidence this route ran or passed.
