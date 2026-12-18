# GET: portfolio_performance

**Family:** finance. **Status:** Proposed / NotRun.  
**Pinned handler:** [portfolio_performance](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L2165). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /investment-monitoring/portfolios/:portfolio_id/performance` in records subtree; [registration line 9730](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9730).
- `GET /records/investment-monitoring/portfolios/:portfolio_id/performance` in records subtree; [registration line 9758](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9758).

## Preservation and authority

Finance supplies observations, analytical projections and trade-document evidence. No custody, transaction execution, securities order, external settlement or Ledger receipt is inferred. Distinguish tracked position and independently observed price basis from actual brokerage or custody. Maintain original instrument and currency identity.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/continue_shutdown_http.rs) is context only, not evidence this route ran or passed.
