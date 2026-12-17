# POST: post_pos_inventory_reconcile

**Family:** pos. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_pos_inventory_reconcile](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12848). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, Json. Source call references: pos::pos_reconcile_inventory. 

## Registered routes

- `POST /pos-integration/inventory/reconcile` in service root; [registration line 18212](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18212).

## Preservation and authority

POS records and syncs observations only. Track device incarnation, source identity and exact typed source amounts; never imply payment initiation, reconciliation or posting automatically. Operational Inventory owns target movement; an observation, sync or adjustment proposal must retain stable intent and separate applied evidence.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/pos_integration_http.rs) is context only, not evidence this route ran or passed.
