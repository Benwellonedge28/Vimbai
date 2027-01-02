# Ownership

This file owns the Ledger Services `queries/aggregation/mod` contract for authorized ledger query consumer. Its source destination, `rust/crates/kernel/ledger-services/src/queries/aggregation/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 864; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Dispatch exact aggregation operations without redefining accounting sign or rounding policy.

Qualify only the selection actually covered; an acknowledgement is not proof of complete source coverage.

Reconciliation rule: Aggregate facade preserves amount basis and coverage independently from a computed subtotal. Direct child contracts: `account_totals.rs`, `dimension_totals.rs`, `exact_totals.rs`, `grouped_movements.rs`, `temporal_totals.rs`.

# Integration

```text
pinned query selection and owner-issued snapshot
   ↓
rust/crates/kernel/ledger-services/src/queries/aggregation/mod.rs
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

Historical named case `LS96-03` (NotRun), exact verified owner master line 12352; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic same-currency subset totals 10 with required member absent; return subtotal 10 and partial coverage.

[LS96-03 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, read the same selection in one pass and resumed after a failure, including equal timestamp rows and a changed snapshot. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
