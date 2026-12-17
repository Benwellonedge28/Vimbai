# POST: post_documents_batch

**Family:** documents. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_documents_batch](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11676). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. Source call references: documents::documents::upload_documents. 

## Registered routes

- `POST /document/documents/batch` in service root; [registration line 17943](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17943).
- `POST /files/batch` in service root; [registration line 18068](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18068).

## Preservation and authority

Documents owns exact source revisions and derivative lineage. A metadata success or generated preview is not proof of stored original or OCR. Qualified result explains per-member or all-or-nothing state explicitly. An accepted prefix cannot qualify a complete batch.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/documents_http.rs) is context only, not evidence this route ran or passed.
