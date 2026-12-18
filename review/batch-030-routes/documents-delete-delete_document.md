# DELETE: delete_document

**Family:** documents. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_document](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11808). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, GraphState. Source call references: documents::documents::delete_document. 

## Registered routes

- `DELETE /document/documents/:document_id` in service root; [registration line 17949](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17949).
- `DELETE /files/:document_id` in service root; [registration line 18074](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18074).

## Preservation and authority

Documents owns exact source revisions and derivative lineage. A metadata success or generated preview is not proof of stored original or OCR. Deletion/retirement authorization and independent custody disposition are distinct; keep retention holds and historical links intact.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/documents_http.rs) is context only, not evidence this route ran or passed.
