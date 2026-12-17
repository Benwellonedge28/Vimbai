# GET: appropriation_check

**Family:** budget. **Status:** Proposed / NotRun.  
**Pinned handler:** [appropriation_check](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L3279). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, GraphState. 

## Registered routes

- `GET /records/appropriation-control/check/:appropriation_id` in records subtree; [registration line 10326](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L10326).
- `GET /appropriation-control/check/:appropriation_id` in service root; [registration line 19834](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19834).

## Preservation and authority

Budgeting owns plan and scenario revisions. Verified actuals, underlying commitments and accounting postings remain independently authoritative. Distinguish scoped authorization proposal, budget allocation/consumption and actual Ledger commitment. Compare exact limits at approved revision and cut.

## Acceptance

Compare exact authorised read and stable scopes, cut and page semantics. Check no independent business mutation occurred. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
