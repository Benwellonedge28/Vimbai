# GET: get_npo_scale_org_members

**Family:** npo. **Status:** Proposed / NotRun.  
**Pinned handler:** [get_npo_scale_org_members](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L8317). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. 

## Registered routes

- `GET /npo-scale/orgs/:org_id/members` in service root; [registration line 19445](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19445).

## Preservation and authority

NPO owns fund restrictions, qualified donor/beneficiary/project observations and domain workflow. Preserve scoped organizational authority; approval, generated artifacts, qualified accounting and external money movement are distinct. Scope role and Book membership change independently of recorded profile. Preserve exact historical membership and current authorized view.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_org_book_http.rs) is context only, not evidence this route ran or passed.
