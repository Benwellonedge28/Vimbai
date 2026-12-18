# POST: post_webhook_dispatch

**Family:** webhooks. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_webhook_dispatch](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12376). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: webhooks::webhooks::dispatch_event. 

## Registered routes

- `POST /dispatch/:company_id` in service root; [registration line 18136](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18136).

## Preservation and authority

Webhooks owns endpoint registrations, scoped dispatch attempts and provider receipt evidence. Do not allow a synthetic response, transport acknowledgment or endpoint configuration to prove recipient application or a financial effect. Recheck current authorized endpoint/audience and published event revision before any synthetic provider dispatch; independently record accepted, rejected or unknown delivery against the original identity.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/webhooks_http.rs) is context only, not evidence this route ran or passed.
