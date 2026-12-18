# ACCOUNTING-EXACT-BASE-SUM

**Evidence lane:** Accounting and Ledger. **Status:** Proposed / NotRun.

Design baselines: [LEDGER-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md); [LEDGER-SERVICES-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). These baselines identify contract ownership, not evidence that the integration exists.

## Controlled comparison

Compare 0.10+0.20 against credits 0.30 and 0.29.

## What must be observed

Core validates exact first only; Accounting includes only owner-committed entries.

## Independent witnesses and stop condition

Accounting records scoped cut and receipt composition; Core supplies validation evidence; actual writer supplies durable owner outcome. Record the tested commit and deployment profile, scoped fixture and initial/final owner state. Compare the control and contrast through separate traces. Do not accept a successful API status, broker delivery, simulation result, or dry-run state as a durable outcome. If required authority or interface is unavailable, mark the affected case Blocked, rather than claiming a pass. Use only isolated synthetic setups with no external payment, notification or publication.
