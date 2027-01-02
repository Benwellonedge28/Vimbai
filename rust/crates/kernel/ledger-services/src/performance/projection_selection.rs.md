<!-- Projection Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `performance/projection_selection` contract for ledger reader or verification worker. The pinned owner design declares `src/performance/projection_selection.rs` at line 1111.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require proof of generation, coverage and freshness before replacing authoritative source read with a projection. Optimized paths must preserve ordered source coverage, authorization, precision and result grade.

# Integration

~~~text
snapshot-qualified execution plans and measurements
   ↓
Projection Selection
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

**Proposed; NotRun.** Given: The index reports position 120 but has missing position 119 and a fast plan yields the same aggregate total as a full scan. Expected: Do not qualify the index read at cut 120. Fall back explicitly to a qualifying owner read if allowed, or report insufficient coverage. In this module, compare full and optimized runs under identical inputs, then introduce a stale index or change in source lineage and verify downgrade or explicit fallback. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `projection_selection.rs`. The ledger kernel's own types are reused rather than made again.
