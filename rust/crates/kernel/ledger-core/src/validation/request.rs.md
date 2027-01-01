# src/validation/request.rs

## As built, 2027-01-01

A request to validate: the Book, what kind of posting it is, and the edition the caller expects the Book to be at. Leaving the edition out is different from giving zero, and both are kept as given.

| Rule | Where it is tested |
| --- | --- |
| An edition left out and an edition of zero come back different | `an_edition_left_out_and_an_edition_of_zero_come_back_different` in this file |

## The design

# Ownership

This file owns the Ledger Core `validation/request` contract for qualified posting preparer. Its source destination, `rust/crates/kernel/ledger-core/src/validation/request.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 512; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind mandatory inputs, source scope, posting kind and expected versions before any financial calculation.

Legacy float results never supply exact posting qualification.

Reconciliation rule: Validation request description preserves omitted expected version separately from an explicit numeric zero version.

# Integration

```text
complete declared journal group and applicable policy evidence
   ↓
rust/crates/kernel/ledger-core/src/validation/request.rs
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

## lc100-validation-request

New local acceptance (NotRun): Serialize fixture with expected revision omitted and another with explicit 0; round-trip distinct presence states.

Historical reference LC98-02 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-02 acceptance (historical unresolved reference) (NotRun). In this module, vary a low-order exact amount and provide a structurally invalid line in separate cases. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
