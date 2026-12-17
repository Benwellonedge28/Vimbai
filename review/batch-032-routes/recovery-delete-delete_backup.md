# DELETE: delete_backup

**Family:** recovery. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_backup](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14506). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: data::backup::delete_backup. 

## Registered routes

- `DELETE /backups/:id` in service root; [registration line 18433](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18433).

## Preservation and authority

Keep metadata registration, verified archive bytes, isolated readback and selected restored state separate. Metadata digest or requested restore is not reliable recovery. Separate local metadata removal from physical cleanup and current retention holds. Do not advertise deletion proof without custody evidence.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/encrypted_backup_http.rs) is context only, not evidence this route ran or passed.
