# GW-message-bus: gateway compatibility contract

**Status:** Proposed / NotRun.  
**Catalogue:** [/message-bus](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/services.json#L629). **Configured unversioned policy:** preserve configured prefix for unversioned forwarding. Target capability is the shared Rust API in this pinned design; a configured address does not prove deployment. Both base and versioned forms have source registration; they do not acquire proven parity by sharing a handler.

## Rust source comparison

[GET /message-bus/event-types](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18489); [GET /message-bus/events](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18483); [POST /message-bus/events/:event_type/publish](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18479) These are matching literal registrations in selected Rust sources; no claim that every method is covered or the gateway has been tested.

## Required release evidence

Distinguish admitted origin, local transport, provider result and downstream effect. Test only with synthetic scoped recipients. On isolated approved fixtures, match the exact client operation method, effective upstream path and response classification independently through the assembled profile. Exercise both configured styles (base and versioned form) only where registration supports them and report explicit differences, without implying that versioning admits methods or roles. Do not silently alter response shapes or weaken scope, timeout or business-owner evidence. Required unknown routing or missing upstream match blocks qualification; a retry may not manufacture a new business intent.

Reference [source observations](../BATCH-037-GATEWAY-OBSERVATIONS.md) and the existing API compatibility contracts for the intended operation. No live gateway actions or runtime tests were performed.
