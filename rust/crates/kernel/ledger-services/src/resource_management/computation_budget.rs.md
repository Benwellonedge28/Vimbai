# Ownership

This file owns the Ledger Services `resource_management/computation_budget` contract for bounded ledger query or scheduled worker. Its source destination, `rust/crates/kernel/ledger-services/src/resource_management/computation_budget.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1087; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Charge normalizing, aggregation and verification work with checked arithmetic; preserve exact monetary precision.

Work exhaustion changes coverage and progress, never accounting semantics.

Reconciliation rule: Observed computational work and exact data value remain independent fields.

# Integration

```text
Runtime budgets and approved request scope
   ↓
rust/crates/kernel/ledger-services/src/resource_management/computation_budget.rs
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

## ls100-resource-management-computation-budget

New local acceptance (NotRun): A synthetic exact input 1.2345678 is processed under small and larger fixture work caps; partial result reports resource limit and no rounded value.

Historical reference LS96-08 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS96-08 acceptance (historical unresolved reference) (NotRun). In this module, force exhaustion or cancellation at a durable boundary and compare subsequent remaining work with an uninterrupted run. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `computation_budget.rs`. Tested by `running_out_says_how_far_it_got_and_gives_no_total`. The ledger kernel's own types are reused rather than made again.
