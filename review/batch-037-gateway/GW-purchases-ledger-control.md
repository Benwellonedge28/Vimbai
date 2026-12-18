# GW-purchases-ledger-control: gateway compatibility contract

**Status:** Proposed / NotRun.  
**Catalogue:** [/purchases-ledger-control](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/services.json#L821). **Configured unversioned policy:** preserve configured prefix for unversioned forwarding. Target capability is the shared Rust API in this pinned design; a configured address does not prove deployment. Both base and versioned forms have source registration; they do not acquire proven parity by sharing a handler.

## Rust source comparison

[GET /purchases-ledger-control/control-account/summary](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20145); [GET /purchases-ledger-control/creditors](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20149); [GET /purchases-ledger-control/creditors/:creditor_id](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20150) These are matching literal registrations in selected Rust sources; no claim that every method is covered or the gateway has been tested.

## Required release evidence

Keep exact legacy request shapes and issued/source identity; observation and approval do not establish Ledger commitment. On isolated approved fixtures, match the exact client operation method, effective upstream path and response classification independently through the assembled profile. Exercise both configured styles (base and versioned form) only where registration supports them and report explicit differences, without implying that versioning admits methods or roles. Do not silently alter response shapes or weaken scope, timeout or business-owner evidence. Required unknown routing or missing upstream match blocks qualification; a retry may not manufacture a new business intent.

Reference [source observations](../BATCH-037-GATEWAY-OBSERVATIONS.md) and the existing API compatibility contracts for the intended operation. No live gateway actions or runtime tests were performed.
