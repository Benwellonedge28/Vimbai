# GET: get_backups

**Family:** recovery. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_backups](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14432). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. Source call references: data::backup::backups. 

## Registered routes

- `GET /backups` in service root; [registration line 18432](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18432).

## Preservation and authority

Keep metadata registration, verified archive bytes, isolated readback and selected restored state separate. Metadata digest or requested restore is not reliable recovery.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/encrypted_backup_http.rs) is context only, not evidence this route ran or passed.
