# POST: post_creditor_transaction

**Family:** payables. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_creditor_transaction](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17738). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, Json, GraphState. Source call references: payables::purchases_ledger::record_transaction. 

## Registered routes

- `POST /creditor-transactions` in service root; [registration line 18828](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18828).

## Preservation and authority

Payables owns obligation administration and qualified projections; actual settlement observation and Ledger commitment have separate evidence.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs) is context only, not evidence this route ran or passed.
