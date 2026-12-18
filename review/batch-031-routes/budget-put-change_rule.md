# PUT: change_rule

**Family:** budget. **Status:** Proposed / NotRun.  
**Pinned handler:** [change_rule](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L2975). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, Json, GraphState. 

## Registered routes

- `PUT /records/scenario-modeling/rules/:rule_id` in records subtree; [registration line 10375](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L10375).
- `PUT /scenario-modeling/rules/:rule_id` in service root; [registration line 19851](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19851).

## Preservation and authority

Budgeting owns plan and scenario revisions. Verified actuals, underlying commitments and accounting postings remain independently authoritative. Treat evaluation policy as a versioned candidate until admitted. Historical results retain original rule edition, source cut and immutable assumptions.

## Acceptance

Check expected version and current scope for a conditional record change, or verify read-like behavior if applicable. Preserve rejected and outcome-unknown results without guessing a commit. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
