# GET: interim_dividends

**Family:** equity. **Status:** Proposed / NotRun.  
**Pinned handler:** [interim_dividends](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L6652). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /records/retained-profits/interim-dividends` in records subtree; [registration line 9222](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9222).
- `GET /retained-profits/interim-dividends` in service root; [registration line 19259](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19259).

## Preservation and authority

Equity owns holder and corporate-action evidence; Accounting interprets and Ledger alone attests commitment. An action record never initiates trades, custody or transfers. Pin eligible holder cohort, class version, record date and exact entitlement. Declaration, local observation, independently posted receipt and external settlement are different outcomes.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/equity_published_addresses_http.rs) is context only, not evidence this route ran or passed.
