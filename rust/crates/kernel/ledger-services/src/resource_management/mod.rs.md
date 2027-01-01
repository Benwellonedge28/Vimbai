# Ownership

This file owns the Ledger Services `resource_management/mod` contract for bounded ledger query or scheduled worker. Its source destination, `rust/crates/kernel/ledger-services/src/resource_management/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1083; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose scoped work budgets and continuation contracts; never redefine limits as financial policy.

Work exhaustion changes coverage and progress, never accounting semantics.

Reconciliation rule: Resource view facade composes declared budget and measured consumption as separate descriptors independent of financial meaning. Direct child contracts: `budget.rs`, `cancellation.rs`, `computation_budget.rs`, `continuation.rs`, `evidence_budget.rs`, `exhaustion.rs`, `memory_budget.rs`, `pagination_budget.rs`, `progress.rs`, `query_budget.rs`, `result_budget.rs`, `streaming_budget.rs`, `verification_budget.rs`.

# Integration

```text
Runtime budgets and approved request scope
   ↓
rust/crates/kernel/ledger-services/src/resource_management/mod.rs
   ↓
bounded ledger query or scheduled worker
```

Logical typed contract: BudgetPolicy, Checkpoint, StopReason, Scope, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped resource management work. Use bounded buffers, native concurrency and explicit ownership/cleanup on all stop paths. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded buffers, native concurrency and explicit ownership/cleanup on all stop paths. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for BudgetExhausted, Cancelled, RestartRequired. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BudgetPolicy, Checkpoint, StopReason, Scope, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-08` (NotRun), exact verified owner master line 12362; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A fixture requests 5 work units and observes 3 consumed; report 5,3 and separate observed-result coverage.

[LS96-08 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, force exhaustion or cancellation at a durable boundary and compare subsequent remaining work with an uninterrupted run. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
