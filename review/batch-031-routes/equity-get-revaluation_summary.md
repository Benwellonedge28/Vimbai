# GET: revaluation_summary

**Family:** equity. **Status:** Proposed / NotRun.  
**Pinned handler:** [revaluation_summary](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L7255). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: assets::revaluation_summary. 

## Registered routes

- `GET /records/revaluation-reserve/summary/:company_id` in records subtree; [registration line 9384](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9384).
- `GET /revaluation-reserve/summary/:company_id` in service root; [registration line 19388](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19388).

## Preservation and authority

Equity owns holder and corporate-action evidence; Accounting interprets and Ledger alone attests commitment. An action record never initiates trades, custody or transfers. Retain previous valuation and exact classified difference, effective valuation source and method; report output cannot change posted state.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/equity_published_addresses_http.rs) is context only, not evidence this route ran or passed.
