# src/performance/allocation_strategy.rs

## As built, 2027-01-01

How lines are held in memory for checking. Whatever the layout, two lines with the same figures stay two lines, in the order recorded; nothing is merged or sorted away.

| Rule | Where it is tested |
| --- | --- |
| Two lines with equal figures stay two in order | `two_lines_with_equal_figures_stay_two_in_order` in this file |

## The design

# Ownership

This file owns the Ledger Core `performance/allocation_strategy` contract for qualified data-path caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/performance/allocation_strategy.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1589; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Choose bounded data structures that preserve repeated record/line multiplicity and deterministic order.

Optimization must preserve exact results and grade under equal inputs.

Reconciliation rule: Data representation must preserve repeated distinct-line references and stable ordering independent of allocation layout.

# Integration

```text
pinned equivalent input plans and verified evidence
   ↓
rust/crates/kernel/ledger-core/src/performance/allocation_strategy.rs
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

## lc99-09-local-src-performance-allocation-strategy-rs

New local acceptance (NotRun): Read a synthetic list with two equal-valued entries L1 and L2; compare alternate layouts and assert both IDs and order unchanged.

Historical reference LC99-09 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-09 acceptance (historical unresolved reference) (NotRun). In this module, compare streamed and reference executions and expose the same grade or explicit partial results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
