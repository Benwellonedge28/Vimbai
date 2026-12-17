# POST: payback_compare

**Family:** finance. **Status:** Proposed / NotRun.  
**Pinned handler:** [payback_compare](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L2034). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Json. 

## Registered routes

- `POST /payback-period/compare` in records subtree; [registration line 9987](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9987).
- `POST /records/payback-period/compare` in records subtree; [registration line 9993](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9993).

## Preservation and authority

Finance supplies observations, analytical projections and trade-document evidence. No custody, transaction execution, securities order, external settlement or Ledger receipt is inferred. Qualify elapsed-time basis and explicit no-recovery state. Do not turn zero or missing inputs into successful payback.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/continue_shutdown_http.rs) is context only, not evidence this route ran or passed.
