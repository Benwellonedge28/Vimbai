# src/performance/incremental_validation.rs

## As built, 2027-01-01

A check done earlier counts only while everything it depended on is at the same edition. When any input, policy or record it read moves, every check that depended on it is done again.

| Rule | Where it is tested |
| --- | --- |
| Only checks that read the moved record are redone | `only_checks_that_read_the_moved_record_are_redone` in this file |

## The design

# Ownership

This file owns the Ledger Core `performance/incremental_validation` contract for qualified data-path caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/performance/incremental_validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1582; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Invalidate all dependent predicates when scoped input, policy or referenced state changes.

Optimization must preserve exact results and grade under equal inputs.

Reconciliation rule: Observed check result retains dependency edition and actual coverage independently of a newer source dataset.

# Integration

```text
pinned equivalent input plans and verified evidence
   ↓
rust/crates/kernel/ledger-core/src/performance/incremental_validation.rs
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

Historical named case `LC99-09` (NotRun), exact verified owner master line 2509; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Fixture says check Q observed under version V1 but current data references V2; historical Q remains observed at V1 and current status unresolved.

[LC99-09 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare streamed and reference executions and expose the same grade or explicit partial results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
