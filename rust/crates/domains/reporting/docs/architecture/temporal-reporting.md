# temporal reporting

**Proposed / NotRun.** [Named master path, line 3304](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3304); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Specify business effective date, recorded cut and exact comparison interval separately

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A backdated correction does not alter the original report reproduced at its earlier recorded cut.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns effective-time and knowledge-cut policy.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob b731c7c7d72a6b1224924ff69cedd226954469a5): The design separates business date, recorded cut and comparison interval.
Proposed protected behavior: Retroactive entries create a new view or approved restatement, not a rewrite of issued editions.

Observed pinned source `rust/crates/domains/reporting/src/reports.rs:69` (`for key in ["period_start", "period_end"] {`): The generation request requires both period boundary fields.

Reconciliation rule: Retain report period independently from creation timestamp and observed source cutoff; unequal cuts must be visible.

# Integration

```text
authorized scoped source evidence
   ↓
effective-time and knowledge-cut policy
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Two reports cover an identical month but different source cutoff timestamps; return distinct reproducibility metadata and no implicit comparability claim.

Proposed acceptance IDs ASX04, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
