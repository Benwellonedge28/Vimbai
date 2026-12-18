# POST: post_bank_adjustments

**Family:** reconciliation. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_bank_adjustments](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17613). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: accounting::ledger_book::create_entry. 

## Registered routes

- `POST /reconcile/:reconciliation_id/post-adjustments` in service root; [registration line 18820](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18820).

## Preservation and authority

Reconcile independently qualified source and target cuts. Check exact scope, anchor and currency, and keep suggested match, accepted evidence and accounting adjustments separate. Return a scoped proposal until exact owner verifies and commits it; this route should not imply funds movement or automatic closure.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
