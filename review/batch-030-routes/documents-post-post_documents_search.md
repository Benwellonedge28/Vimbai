# POST: post_documents_search

**Family:** documents. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_documents_search](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11694). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. Source call references: documents::documents::search_documents. 

## Registered routes

- `POST /document/documents/search` in service root; [registration line 17948](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17948).
- `POST /files/search` in service root; [registration line 18067](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18067).

## Preservation and authority

Documents owns exact source revisions and derivative lineage. A metadata success or generated preview is not proof of stored original or OCR. Search is read-only even when transported as POST. Scope filters precede result/count disclosure. Never qualify absence without coverage.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/documents_http.rs) is context only, not evidence this route ran or passed.
