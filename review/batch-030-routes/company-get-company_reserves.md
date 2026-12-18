# GET: company_reserves

**Family:** company. **Status:** Proposed / NotRun.  
**Pinned handler:** [company_reserves](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L5046). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. Source call references: accounting::company_reserves. 

## Registered routes

- `GET /company-accounting/reserves` in service root; [registration line 18933](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18933).
- `GET /records/company-accounting/reserves` in service root; [registration line 19106](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19106).

## Preservation and authority

Company Accounting views preserve linked Equity evidence and legal entity scope. Independent Ledger owner supplies commitment; no second equity register or brokerage action.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
