# POST: register_company_shareholder

**Family:** company. **Status:** Proposed / NotRun.  
**Pinned handler:** [register_company_shareholder](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L4835). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: HeaderMap, Json, GraphState. Source call references: accounting::register_shareholder. 

## Registered routes

- `POST /company-accounting/shareholders` in service root; [registration line 18913](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18913).
- `POST /records/company-accounting/shareholders` in service root; [registration line 19087](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19087).

## Preservation and authority

Company Accounting views preserve linked Equity evidence and legal entity scope. Independent Ledger owner supplies commitment; no second equity register or brokerage action. Keep exact time-bounded entitlement and authorised audience. Display name or shared listing doesn't reassign ownership.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
