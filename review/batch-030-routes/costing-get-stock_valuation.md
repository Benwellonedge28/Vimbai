# GET: stock_valuation

**Family:** costing. **Status:** Proposed / NotRun.  
**Pinned handler:** [stock_valuation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L346). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /records/absorption-costing/stock-valuation` in records subtree; [registration line 9082](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9082).
- `GET /absorption-costing/stock-valuation` in service root; [registration line 18856](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18856).

## Preservation and authority

Costing owns qualified derived cost and method evidence. Use exact Common values and canonical Calculations where appropriate; Inventory retains physical stock and Accounting/Ledger owns recognition. Prove exact inventory quantity and cost basis at common cut. Unknown valuation doesn't change physical stock or default to zero.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/costing_prefixes_http.rs) is context only, not evidence this route ran or passed.
