# GET: get_cache_stats

**Family:** cache. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_cache_stats](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L12476). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. Source call references: cache::cache::cache_totals. 

## Registered routes

- `GET /cache-stats` in service root; [registration line 18145](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18145).
- `GET /cache/stats` in service root; [registration line 20001](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20001).

## Preservation and authority

Cache owns derived data only. Missing or deleted cached copy never proves source absence or a financial effect; a hit cannot widen source authorization. Cache counts are explicitly profile/time-dependent derivatives, not source inventory or authoritative completeness.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/cache_http.rs) is context only, not evidence this route ran or passed.
