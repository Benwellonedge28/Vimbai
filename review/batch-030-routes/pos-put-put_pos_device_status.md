# PUT: put_pos_device_status

**Family:** pos. **Status:** Proposed / NotRun.  
**Pinned handler:** [put_pos_device_status](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12733). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: pos::pos_set_status. 

## Registered routes

- `PUT /pos-integration/devices/:id/status` in service root; [registration line 18188](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18188).

## Preservation and authority

POS records and syncs observations only. Track device incarnation, source identity and exact typed source amounts; never imply payment initiation, reconciliation or posting automatically.

## Acceptance

Check expected version and current scope for a conditional record change, or verify read-like behavior if applicable. Preserve rejected and outcome-unknown results without guessing a commit. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/pos_integration_http.rs) is context only, not evidence this route ran or passed.
