# DELETE: remove_budget

**Family:** budget. **Status:** Proposed / NotRun.  
**Pinned handler:** [remove_budget](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L3352). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. 

## Registered routes

- `DELETE /records/budget-register/budgets/:budget_id` in records subtree; [registration line 9097](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9097).

## Preservation and authority

Budgeting owns plan and scenario revisions. Verified actuals, underlying commitments and accounting postings remain independently authoritative.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
