# GET: get_document_preview

**Family:** documents. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_document_preview](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11772). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: documents::documents::preview_document. 

## Registered routes

- `GET /document/documents/:document_id/preview` in service root; [registration line 17957](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17957).
- `GET /files/:document_id/preview` in service root; [registration line 18081](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18081).

## Preservation and authority

Documents owns exact source revisions and derivative lineage. A metadata success or generated preview is not proof of stored original or OCR. Return verified derivative only at original revision under current audience; distinguish missing original from unavailable preview.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/documents_http.rs) is context only, not evidence this route ran or passed.
