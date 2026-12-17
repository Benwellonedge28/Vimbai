# POST: reconcile_purchases_control_account

**Family:** payables. **Status:** Proposed / NotRun.  
**Pinned handler:** [reconcile_purchases_control_account](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17820). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. Source call references: payables::purchases_ledger::purchases_reconcile. 

## Registered routes

- `POST /purchases-reconcile` in service root; [registration line 18831](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18831).

## Preservation and authority

Payables owns obligation administration and qualified projections; actual settlement observation and Ledger commitment have separate evidence. Required reconciliation uses two independently attested scope/cut witnesses. Internal equal sums alone cannot prove matched balance.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs) is context only, not evidence this route ran or passed.
