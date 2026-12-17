# PUT: put_automation_schedule_resume

**Family:** reporting. **Status:** Proposed / NotRun.  
**Pinned handler:** [put_automation_schedule_resume](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L16376). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. Source call references: reporting_services::automation::resume_schedule. 

## Registered routes

- `PUT /schedules/:id/resume` in service root; [registration line 18635](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18635).
- `PUT /report-automation/schedules/:schedule_id/resume` in service root; [registration line 20074](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20074).

## Preservation and authority

Reporting owns derived output and audience-scoped release, not source facts, qualified artifact storage or financial postings. Incomplete cut disclosures stay visible. Treat schedule definition, timed occurrence, accepted execution, artifact and approved release as separate identities. A successful metadata update is not execution.

## Acceptance

Check expected version and current scope for a conditional record change, or verify read-like behavior if applicable. Preserve rejected and outcome-unknown results without guessing a commit. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/reporting_automation_http.rs) is context only, not evidence this route ran or passed.
