# Ownership

This file owns the Ledger Services `queries/pagination/completeness` contract for authorized ledger query consumer. Its source destination, `rust/crates/kernel/ledger-services/src/queries/pagination/completeness.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 863; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Qualify complete only when the last in-range key and expected source partitions are verified.

Qualify only the selection actually covered; an acknowledgement is not proof of complete source coverage.

Reconciliation rule: Page read completion does not establish entire requested selection coverage without expected endpoint evidence.

# Integration

```text
pinned query selection and owner-issued snapshot
   ↓
rust/crates/kernel/ledger-services/src/queries/pagination/completeness.rs
   ↓
authorized ledger query consumer
```

Logical typed contract: QueryIdentity, RecordedCut, StableOrderKey, Coverage, ReadGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped queries work. Apply bounded batches and backpressure; no silent truncation and no cursor advancement ahead of completion. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Apply bounded batches and backpressure; no silent truncation and no cursor advancement ahead of completion. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for ScopeChanged, SnapshotExpired, IncompleteCoverage. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with QueryIdentity, RecordedCut, StableOrderKey, Coverage, ReadGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## ls100-queries-pagination-completeness

New local acceptance (NotRun): Synthetic page includes items A,B but expected endpoint C is unexamined; mark page observed and selection incomplete.

Historical reference LS96-03 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS96-03 acceptance (historical unresolved reference) (NotRun). In this module, read the same selection in one pass and resumed after a failure, including equal timestamp rows and a changed snapshot. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `completeness.rs`. The ledger kernel's own types are reused rather than made again.
