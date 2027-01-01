# Ownership

This file owns the Ledger Services `performance/indexed_lookup` contract for ledger reader or verification worker. Its source destination, `rust/crates/kernel/ledger-services/src/performance/indexed_lookup.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1106; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Accept an index only if its coverage and edition satisfy the query; stale index returns incomplete candidates or triggers an explicit alternate read.

Optimized paths must preserve ordered source coverage, authorization, precision and result grade.

Reconciliation rule: Observed index cut and requested snapshot remain separately visible even if visible amounts agree.

# Integration

```text
snapshot-qualified execution plans and measurements
   ↓
rust/crates/kernel/ledger-services/src/performance/indexed_lookup.rs
   ↓
ledger reader or verification worker
```

Logical typed contract: PlanVersion, InputCut, Coverage, ExactResult, EvidenceGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

Historical named case `LS96-09` (NotRun), exact verified Candidate 100 owner master line 12364; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Index reports C1 with total 20 and request specifies C2; return mismatch rather than complete C2 coverage.

[LS96-09 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, compare full and optimized runs under identical inputs, then introduce a stale index or change in source lineage and verify downgrade or explicit fallback. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `indexed_lookup.rs`. The ledger kernel's own types are reused rather than made again.
