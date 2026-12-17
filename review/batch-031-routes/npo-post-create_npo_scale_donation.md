# POST: create_npo_scale_donation

**Family:** npo. **Status:** Proposed / NotRun.  
**Pinned handler:** [create_npo_scale_donation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L8558). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, Json, GraphState. 

## Registered routes

- `POST /npo-scale/orgs/:org_id/donations` in service root; [registration line 19475](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19475).

## Preservation and authority

NPO owns fund restrictions, qualified donor/beneficiary/project observations and domain workflow. Preserve scoped organizational authority; approval, generated artifacts, qualified accounting and external money movement are distinct. Only record qualified observed contributions with source provenance and exact currency. Receipt/disposition is not money handling or post acceptance.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_org_book_http.rs) is context only, not evidence this route ran or passed.
