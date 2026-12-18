# POST: post_automation_schedule_run

**Family:** reporting. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_automation_schedule_run](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L16324). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, RawQuery, HeaderMap, GraphState. Source call references: reporting_services::automation::run_report. 

## Registered routes

- `POST /schedules/:id/run` in service root; [registration line 18633](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18633).
- `POST /report-automation/schedules/:schedule_id/run` in service root; [registration line 20066](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L20066).

## Preservation and authority

Reporting owns derived output and audience-scoped release, not source facts, qualified artifact storage or financial postings. Incomplete cut disclosures stay visible. Treat schedule definition, timed occurrence, accepted execution, artifact and approved release as separate identities. A successful metadata update is not execution.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/reporting_automation_http.rs) is context only, not evidence this route ran or passed.
