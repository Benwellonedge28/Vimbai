# src/performance/cost_estimation.rs

## As built, 2027-01-01

An estimate of what a check will cost before it runs, so a caller can set a budget. An estimate is advice: the budget, not the estimate, stops the work.

| Rule | Where it is tested |
| --- | --- |
| A longer history is estimated to cost more and a huge one does not wrap | `a_longer_history_is_estimated_to_cost_more_and_a_huge_one_does_not_wrap` in this file |

## The design

# Ownership

This file owns the Ledger Core `performance/cost_estimation` contract for qualified data-path caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/performance/cost_estimation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1591; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record workload assumption and measured output coverage separately; no cost optimization can drop mandatory predicates.

Optimization must preserve exact results and grade under equal inputs.

Reconciliation rule: Estimated workload, measured usage and actual membership coverage are separate fields.

# Integration

```text
pinned equivalent input plans and verified evidence
   ↓
rust/crates/kernel/ledger-core/src/performance/cost_estimation.rs
   ↓
qualified data-path caller
```

Logical typed contract: PlanEdition, SourceCut, InputScope, ExactOutput, Grade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped performance work. Use bounded work with exact deterministic reduction; never drop evidence to meet a target. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded work with exact deterministic reduction; never drop evidence to meet a target. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StalePlan, UnprovenCoverage, ResultMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanEdition, SourceCut, InputScope, ExactOutput, Grade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc99-09-local-src-performance-cost-estimation-rs

New local acceptance (NotRun): A synthetic estimate predicts 5 records while measured coverage is 3; record estimate 5 and actual 3 without asserting complete.

Historical reference LC99-09 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-09 acceptance (historical unresolved reference) (NotRun). In this module, compare streamed and reference executions and expose the same grade or explicit partial results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
