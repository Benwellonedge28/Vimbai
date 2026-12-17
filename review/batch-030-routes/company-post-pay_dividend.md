# POST: pay_dividend

**Family:** company. **Status:** Proposed / NotRun.  
**Pinned handler:** [pay_dividend](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L4971). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, Json, GraphState. Source call references: accounting::pay_dividend. 

## Registered routes

- `POST /company-accounting/dividends/:dividend_id/pay` in service root; [registration line 18924](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18924).

## Preservation and authority

Company Accounting views preserve linked Equity evidence and legal entity scope. Independent Ledger owner supplies commitment; no second equity register or brokerage action. Distinguish declaration, recorded external disposition and authoritative Ledger effect. Never initiate payment; preserve original identity across any registered method variants.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
