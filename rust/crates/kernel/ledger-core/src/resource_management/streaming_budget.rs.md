# src/resource_management/streaming_budget.rs

## As built, 2027-01-01

Reading a long run in pages under a budget. When the budget runs out the stream stops at a page boundary and says where; the pages not read are reported as not run, and no total is made from what was read.

| Rule | Where it is tested |
| --- | --- |
| A budget for two pages reads two and marks the third not run | `a_budget_for_two_pages_reads_two_and_marks_the_third_not_run` in this file |

## The design

# Ownership

This file owns the Ledger Core `resource_management/streaming_budget` contract for financial validation executor. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/resource_management/streaming_budget.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1556; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Support explicit backpressure and resumable ordered state; no dropped mandatory members.

Resource exhaustion may lower coverage but may not change exact semantics.

Reconciliation rule: A stream retains explicit observed position and remaining coverage when caller budget is exhausted.

# Integration

```text
scoped work specification and resource accounting
   ↓
rust/crates/kernel/ledger-core/src/resource_management/streaming_budget.rs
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

## lc99-09-local-src-resource-management-streaming-budget-rs

New local acceptance (NotRun): Three pages expected but budget stops after page 2; assert page 2 observed and page 3 NotRun, no fabricated total.

Historical reference LC99-09 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-09 acceptance (historical unresolved reference) (NotRun). In this module, force exhaustion before mandatory completion then resume at the last safe boundary. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
