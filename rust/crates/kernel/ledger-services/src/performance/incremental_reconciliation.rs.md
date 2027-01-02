<!-- Incremental Reconciliation owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `performance/incremental_reconciliation` contract for ledger reader or verification worker. The pinned owner design declares `src/performance/incremental_reconciliation.rs` at line 11260.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Invalidate affected matches when either input or policy changes; never retain a match solely because amounts stay equal. Optimized paths must preserve ordered source coverage, authorization, precision and result grade.

# Integration

~~~text
snapshot-qualified execution plans and measurements
   ↓
Incremental Reconciliation owner evidence
   ↓
ledger reader or verification worker
~~~

# Scalability

No semantic limit is imposed on eligible scoped performance work. Budget concurrent work and buffers, release stale snapshots and never promote a cheaper partial path to success. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Budget concurrent work and buffers, release stale snapshots and never promote a cheaper partial path to success. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncomparablePlan, InvalidWatermark, ResultMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanVersion, InputCut, Coverage, ExactResult, EvidenceGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: The index reports position 120 but has missing position 119 and a fast plan yields the same aggregate total as a full scan. Expected: Do not qualify the index read at cut 120. Fall back explicitly to a qualifying owner read if allowed, or report insufficient coverage. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `incremental_reconciliation.rs`. The ledger kernel's own types are reused rather than made again.
