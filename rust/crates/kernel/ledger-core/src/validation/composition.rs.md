# src/validation/composition.rs

## As built, 2027-01-01

A validation summary keeps each kind of check apart: structure, figures, period, policy and Book. A check that did not run is shown as not run, and the summary is complete only when every kind ran and passed.

| Rule | Where it is tested |
| --- | --- |
| A period check that did not run leaves the summary incomplete | `a_period_check_that_did_not_run_leaves_the_summary_incomplete` in this file |

## The design

# Ownership

This file owns the Ledger Core `validation/composition` contract for qualified posting preparer. Its source destination, `rust/crates/kernel/ledger-core/src/validation/composition.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 516; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require structural, period, policy and scope checks at appropriate stages without duplicating Central predicate ownership.

Legacy float results never supply exact posting qualification.

Reconciliation rule: Read-side validation summary retains per-category outcomes rather than merging independent assessments into one numerical result.

# Integration

```text
complete declared journal group and applicable policy evidence
   ↓
rust/crates/kernel/ledger-core/src/validation/composition.rs
   ↓
qualified posting preparer
```

Logical typed contract: ValidationRequest, ExactTotals, OrderedViolations, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped validation work. Use bounded deterministic validation and mark any unchecked mandatory predicate. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded deterministic validation and mark any unchecked mandatory predicate. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidLine, Unbalanced, IncompleteEvidence. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ValidationRequest, ExactTotals, OrderedViolations, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc100-validation-composition

New local acceptance (NotRun): Synthetic structure result is observed, period result unknown and amount result passes; summary preserves all and overall coverage incomplete.

Historical reference LC98-02 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-02 acceptance (historical unresolved reference) (NotRun). In this module, vary a low-order exact amount and provide a structurally invalid line in separate cases. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
