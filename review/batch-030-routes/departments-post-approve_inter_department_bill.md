# POST: approve_inter_department_bill

**Family:** departments. **Status:** Proposed / NotRun.  
**Pinned handler:** [approve_inter_department_bill](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L4674). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, Json, GraphState. Source call references: accounting::approve_inter_department_bill. 

## Registered routes

- `POST /departmental-accounting/inter-department-bills/:bill_id/approve` in service root; [registration line 18902](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18902).
- `POST /records/departmental-accounting/inter-department-bills/:bill_id/approve` in service root; [registration line 19073](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19073).

## Preservation and authority

Departmental Accounting defines scoped reporting dimensions, not new legal identity or independent ledger balances. Preserve exact source citations and chosen read cut. Bind bill and approval to exact amount, parties and revision; an internal proposal or approval does not authorize financial recognition.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. No test case was asserted for this selected route.
