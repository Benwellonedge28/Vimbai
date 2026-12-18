# GET: get_webhook_endpoints

**Family:** webhooks. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_webhook_endpoints](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12360). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: webhooks::webhooks::endpoints_of. 

## Registered routes

- `GET /endpoints/:company_id` in service root; [registration line 18135](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18135).

## Preservation and authority

Webhooks owns endpoint registrations, scoped dispatch attempts and provider receipt evidence. Do not allow a synthetic response, transport acknowledgment or endpoint configuration to prove recipient application or a financial effect. Bind exact subscription endpoint, event types and current approval. Endpoint registration doesn't initiate a send, and no raw credentials belong in output or audit evidence.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/webhooks_http.rs) is context only, not evidence this route ran or passed.
