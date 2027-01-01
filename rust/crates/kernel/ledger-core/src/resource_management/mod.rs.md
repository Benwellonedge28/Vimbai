# resource_management/mod.rs

## As built, 2027-01-01

How much work a check may do. The budget itself is Common's; this module only uses it, so there is no second kind of budget.

## The design

# Ownership

This file owns the Ledger Core `resource_management/mod` contract for financial validation executor. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/resource_management/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1546; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish kernel budget obligations without embedding a scheduler or deployment size policy.

Resource exhaustion may lower coverage but may not change exact semantics.

Reconciliation rule: Budget reporting facade retains caller work context, observed consumption and evidence coverage independently of exact source values. Direct child contracts: `budget.rs`, `budget_context.rs`, `cancellation_contract.rs`, `canonicalisation_cost.rs`, `collection_cost.rs`, `consumption.rs`, `decimal_cost.rs`, `exhaustion.rs`, `input_cost.rs`, `proof_cost.rs`, `streaming_budget.rs`, `validation_cost.rs`, `verification.rs`.

# Integration

```text
scoped work specification and resource accounting
   ↓
rust/crates/kernel/ledger-core/src/resource_management/mod.rs
   ↓
financial validation executor
```

Logical typed contract: BudgetEdition, ResourceUsage, SafeBoundary, StopReason. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped resource management work. Bound buffers; cancellations preserve only independently committed state. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound buffers; cancellations preserve only independently committed state. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for BudgetExhausted, InvalidContinuation, Unknown. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BudgetEdition, ResourceUsage, SafeBoundary, StopReason. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC99-09` (NotRun), exact verified owner master line 2509; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic read has cap 4 units, observes 2 consumed and only two source records; preserve 4,2 and partial coverage separately.

[LC99-09 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, force exhaustion before mandatory completion then resume at the last safe boundary. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
