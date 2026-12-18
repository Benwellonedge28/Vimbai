# POST: register_asset

**Family:** assets. **Status:** Proposed / NotRun.  
**Pinned handler:** [register_asset](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L3302). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, Json, GraphState. Source call references: assets::create_asset. 

## Registered routes

- `POST /records/fixed-assets-register/assets` in records subtree; [registration line 9105](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9105).
- `POST /records/fixed-assets-schedule/assets` in records subtree; [registration line 9129](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9129).
- `POST /fixed-assets-register/assets` in service root; [registration line 18861](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18861).
- `POST /fixed-assets-schedule/assets` in service root; [registration line 18867](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18867).

## Preservation and authority

Assets owns register and lifecycle evidence; Accounts and Ledger prove recognized effects independently. Exact valuation, approved method and physical state remain separate attributes.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
