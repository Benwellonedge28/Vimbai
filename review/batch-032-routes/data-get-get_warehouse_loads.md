# GET: get_warehouse_loads

**Family:** data. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_warehouse_loads](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14618). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, GraphState. Source call references: data::warehouse::loads. 

## Registered routes

- `GET /etl` in service root; [registration line 18448](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18448).

## Preservation and authority

Data owns pipeline/dataset metadata and qualified ingestion stage. Metadata, simulating rows, actual source reads and validated materialization are separate. Compare requested source cut, independent rows and query evaluation. A described table or empty shape is not proof of successfully queried stored facts.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/data_shelf_http.rs) is context only, not evidence this route ran or passed.
