# DELETE: delete_cache_entry

**Family:** cache. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_cache_entry](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12456). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: cache::cache::remove. 

## Registered routes

- `DELETE /cache/:key` in service root; [registration line 18141](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18141).
- `DELETE /cache/cache/:key` in service root; [registration line 19997](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19997).

## Preservation and authority

Cache owns derived data only. Missing or deleted cached copy never proves source absence or a financial effect; a hit cannot widen source authorization. Compare actual cache invalidation with unaffected authoritative source state and independently verified scoped policy.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/cache_http.rs) is context only, not evidence this route ran or passed.
