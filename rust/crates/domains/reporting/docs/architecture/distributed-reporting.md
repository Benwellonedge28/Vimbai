# distributed reporting

**Proposed / NotRun.** [Named master path, line 3318](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3318); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Accept source fragments with declared region scope, comparator and certified order/cut; require all mandatory fragments

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

One authorized fragment times out and final aggregate refuses rather than treating it as empty.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns cross-node qualified aggregation.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/automation.rs:329` (`pub fn list_generated_reports(`): The automation module exposes stored report listings independently from their creation operation.

Revision 55 source observation at 2187ba166dcc (blob f2fd102a91e0e7698668501320a49cb00332ac2c): Distributed reporting has a distinct architecture contract.
Proposed qualified behavior: Each segment declares source cut, coverage and exact unit; duplicates, incompatible scopes or missing terminal receipt block aggregate issuance.

Reconciliation rule: Each replica report result retains exact edition and owner source-cut reference; same title or generated date cannot establish identical edition.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
cross-node qualified aggregation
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

File-specific proposed acceptance (NotRun): Mock report R1 on two replicas with same title and timestamp but different edition IDs; retain both and flag unresolved comparison unless their references match.

Proposed acceptance IDs BPX10, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]