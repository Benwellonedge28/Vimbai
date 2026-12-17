# POST: post_expense

**Family:** payables. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_expense](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17838). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, Json, GraphState. Source call references: payables::expenses::claim_expense. 

## Registered routes

- `POST /expenses` in service root; [registration line 18833](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18833).
- `POST /expense-tracking/expenses` in service root; [registration line 18839](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18839).

## Preservation and authority

Payables owns obligation administration and qualified projections; actual settlement observation and Ledger commitment have separate evidence. Claim, approved review and posted expense are distinct. Stale amount or revision requires new qualification and never starts payout.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs) is context only, not evidence this route ran or passed.
