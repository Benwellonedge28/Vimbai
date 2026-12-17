# POST: post_warehouse_query

**Family:** data. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_warehouse_query](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14584). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. Source call references: data::warehouse::run_query. 

## Registered routes

- `POST /query` in service root; [registration line 18447](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18447).

## Preservation and authority

Data owns pipeline/dataset metadata and qualified ingestion stage. Metadata, simulating rows, actual source reads and validated materialization are separate. Compare requested source cut, independent rows and query evaluation. A described table or empty shape is not proof of successfully queried stored facts.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/data_shelf_http.rs) is context only, not evidence this route ran or passed.
