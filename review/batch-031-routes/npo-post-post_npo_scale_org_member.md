# POST: post_npo_scale_org_member

**Family:** npo. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_npo_scale_org_member](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L8329). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. 

## Registered routes

- `POST /npo-scale/orgs/:org_id/members` in service root; [registration line 19445](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19445).

## Preservation and authority

NPO owns fund restrictions, qualified donor/beneficiary/project observations and domain workflow. Preserve scoped organizational authority; approval, generated artifacts, qualified accounting and external money movement are distinct. Scope role and Book membership change independently of recorded profile. Preserve exact historical membership and current authorized view.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_org_book_http.rs) is context only, not evidence this route ran or passed.
