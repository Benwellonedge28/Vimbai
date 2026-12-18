# DELETE: delete_pipeline

**Family:** data. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_pipeline](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L14694). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: data::pipelines::delete_pipeline. 

## Registered routes

- `DELETE /pipelines/:id` in service root; [registration line 18450](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18450).

## Preservation and authority

Data owns pipeline/dataset metadata and qualified ingestion stage. Metadata, simulating rows, actual source reads and validated materialization are separate. Preserve ordered configuration and recorded run provenance. The pinned pipeline can return simulated completed status without processing data, which cannot qualify production ETL.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/data_shelf_http.rs) is context only, not evidence this route ran or passed.
