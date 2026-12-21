# continuous reporting

**Proposed / NotRun.** [Named master path, line 3308](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3308); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Advance monotonically scoped run checkpoints with immutable revisions and explicit correction lineage

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Late source adjustment produces a linked revision, never alters published digest.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns continuous report refresh state.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob f7a48228b6a15bcad033228cdf7d6b55818faf53): The design has a continuous reporting lane.
Proposed qualified behavior: Use stable cursor tied to snapshot and visibility revision; restate a view with a new cut when inputs arrive late and retain previous published editions.

Observed pinned source `rust/crates/domains/reporting/src/automation.rs:258` (`pub fn list_schedules(`): Report schedules are stored and separately listed.

Reconciliation rule: Keep scheduled occurrence identity and independently observed generated edition in continuous reporting, marking skipped occurrence explicitly.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
continuous report refresh state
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

File-specific proposed acceptance (NotRun): Supply two scheduled occurrences, one with observed generated edition and one without; report one completed occurrence and one unresolved rather than two generated.

Proposed acceptance IDs BPX06, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
