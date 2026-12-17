# GET: one_fixed_asset

**Family:** assets. **Status:** Proposed / NotRun.  
**Pinned handler:** [one_fixed_asset](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L3420). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: assets::get_asset. 

## Registered routes

- `GET /records/fixed-assets-register/assets/:asset_id` in records subtree; [registration line 9109](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9109).
- `GET /records/fixed-assets-schedule/assets/:asset_id` in records subtree; [registration line 9133](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9133).
- `GET /fixed-assets-register/assets/:asset_id` in service root; [registration line 18862](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18862).
- `GET /fixed-assets-schedule/assets/:asset_id` in service root; [registration line 18868](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18868).

## Preservation and authority

Assets owns register and lifecycle evidence; Accounts and Ledger prove recognized effects independently. Exact valuation, approved method and physical state remain separate attributes.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
