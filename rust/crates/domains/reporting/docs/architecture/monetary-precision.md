# monetary precision

**Proposed / NotRun.** [Named master path, line 3315](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3315); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Persist exact values through aggregation; apply named rounding only at required presentation boundary

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Sum exact 0.005 values before rounding and distinguish from per-row display totals.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns precision of report measures.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/automation.rs:329` (`pub fn list_generated_reports(`): The report automation owner provides listing of generated report records.

Revision 55 source observation at 2187ba166dcc (blob 51b1c580848ac59df14cabec6c7451a1835a6de6): The design places precision in Reporting's architecture.
Proposed qualified behavior: Carry source unit and exact decimal basis; render two places only when required, and recompute comparison thresholds against unrounded qualified values.

Reconciliation rule: Preserve exact amount representation and currency in stored report edition metadata, separate from formatted display labels and any numeric rounding view.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
precision of report measures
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

File-specific proposed acceptance (NotRun): Read mocked amount 123456789012345678901.550001 in a stored report edition with a shortened display label; original amount remains byte-exact and independent of display rounding.

Proposed acceptance IDs BPX07, BPX10, BPX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]