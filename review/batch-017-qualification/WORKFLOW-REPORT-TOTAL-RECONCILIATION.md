# WORKFLOW-REPORT-TOTAL-RECONCILIATION

**Evidence lane:** Workflow, Events and Reporting. **Status:** Proposed / NotRun.

Design baselines: [WORKFLOW-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md); [PLATFORM-EVENTS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md); [REPORTING-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). These baselines identify contract ownership, not evidence that the integration exists.

## Controlled comparison

Equal total with missing source and balancing compensation versus complete independent receipts.

## What must be observed

Equal numbers don't establish authority; incomplete report not certified.

## Independent witnesses and stop condition

Workflow/Runtime owns orchestration evidence, event transport separately owns delivery, and the domain writer or report owner supplies exact publication state. Record the tested commit and deployment profile, scoped fixture and initial/final owner state. Compare the control and contrast through separate traces. Do not accept a successful API status, broker delivery, simulation result, or dry-run state as a durable outcome. If required authority or interface is unavailable, mark the affected case Blocked, rather than claiming a pass. Use only isolated synthetic setups with no external payment, notification or publication.
