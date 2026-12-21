# dashboard architecture

**Proposed / NotRun.** [Named master path, line 3307](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3307); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Widgets declare scope, provenance and freshness independently; stale indicator survives aggregation

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A stale widget cannot be relabeled current merely because dashboard refreshed.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns dashboard slices and completeness.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob a20ad7f63daacb628587daecfeedd3a43c68941b): Dashboard architecture is documented separately from report publication.
Proposed qualified behavior: Qualify filters and source cuts before retrieval, and invalidate cached KPI summaries on visibility-epoch changes.

Observed pinned source `rust/crates/domains/reporting/src/dashboards.rs:125` (`pub fn load_dashboard(payload: &Value) -> Result<Value, StoreError> {`): Dashboard loading accepts request payload and returns a result.

Reconciliation rule: Bind dashboard widget result to a data cut and explicit provenance, distinguishing configured widget from qualified source result.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
dashboard slices and completeness
   ↓
qualified planning and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified budget lines, input buckets or revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Load a mock dashboard with one widget definition and no source response; widget shows unavailable, not a verified zero value.

Proposed acceptance IDs BPX11, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
