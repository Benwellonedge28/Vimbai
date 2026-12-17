# STORAGE-FILE-CUT

**Evidence lane:** Storage and Offline Sync. **Status:** Proposed / NotRun.

Design baselines: [DATABASE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md); [OFFLINE-SYNC-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md). These baselines identify contract ownership, not evidence that the integration exists.

## Controlled comparison

Interrupt isolated qualified file store before versus after durable root switch.

## What must be observed

Storage observer identifies exact old/new manifest and recovery independently verifies coverage.

## Independent witnesses and stop condition

Storage and recovery own admitted durable state/pointers; Offline Sync qualifies received versus applied state; the separate durable effect owner confirms domain effects. Record the tested commit and deployment profile, scoped fixture and initial/final owner state. Compare the control and contrast through separate traces. Do not accept a successful API status, broker delivery, simulation result, or dry-run state as a durable outcome. If required authority or interface is unavailable, mark the affected case Blocked, rather than claiming a pass. Use only isolated synthetic setups with no external payment, notification or publication.
