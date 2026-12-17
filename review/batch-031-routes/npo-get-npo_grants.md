# GET: npo_grants

**Family:** npo. **Status:** Proposed / NotRun.  
**Pinned handler:** [npo_grants](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L7808). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /npo/grants/` in service root; [registration line 19407](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19407).

## Preservation and authority

NPO owns fund restrictions, qualified donor/beneficiary/project observations and domain workflow. Preserve scoped organizational authority; approval, generated artifacts, qualified accounting and external money movement are distinct. Preserve grant version, agreement restrictions, eligible drawdown and proof separately. No external request or movement of money is authorized.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_org_book_http.rs) is context only, not evidence this route ran or passed.
