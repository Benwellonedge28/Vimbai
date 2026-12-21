# report generation model

**Proposed / NotRun.** [Named master path, line 3302](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3302); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze execution inputs, admitted dependencies and output artifact plan under one run identity

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Worker retry after lost response resolves existing generation instead of creating a second publication.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns versioned report inputs and stage transitions.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob aa00f5692f7de2847667070ee373c7364d97f6b5): Generation design is separate from publication.
Proposed qualified behavior: Fetch comparable fully qualified source cuts, retain draft identification on ready calculations, and independently verify bytes before Generated status.

Observed pinned source `rust/crates/domains/reporting/src/reports.rs:79` (`// kept as shipped: the shipped service answered with this address and produced no file`): The report-shaped response marks itself as a placeholder and has no actual file effect.

Reconciliation rule: Generated status and placeholder link must remain separate from verified artifact completion with bytes and immutable edition reference.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
versioned report inputs and stage transitions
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

File-specific proposed acceptance (NotRun): Invoke synthetic generation with no rendering evidence; present report-shaped response but no artifact or publication status and no downloadable verified edition.

Proposed acceptance IDs BPX13, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
