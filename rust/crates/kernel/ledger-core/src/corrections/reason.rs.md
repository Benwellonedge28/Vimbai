# src/corrections/reason.rs

## As built, 2027-01-01

Why a correction was made: a reason from the owner's register, at the edition it was approved, with any free text beside it. Two corrections with the same words but different reasons stay different.

| Rule | Where it is tested |
| --- | --- |
| The same words under two reasons are two reasons | `the_same_words_under_two_reasons_are_two_reasons` in this file |

## The design

# Ownership

This file owns the Ledger Core `corrections/reason` contract for correction predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/corrections/reason.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 972; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry registered owner-defined correction reason and exact approval edition, not free-text authorization.

A correction is a separate linked effect, never a change to original history.

Reconciliation rule: Correction reason metadata retains owner category and edition separate from free-text description.

# Integration

```text
immutable original and independently proposed correction
   ↓
rust/crates/kernel/ledger-core/src/corrections/reason.rs
   ↓
correction predicate caller
```

Logical typed contract: OriginalEffect, CorrectionRef, ReasonEdition, ScopedLineage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped corrections work. Process repeated line identities without losing multiplicity. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Process repeated line identities without losing multiplicity. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingOriginal, ScopeMismatch, InvalidLink. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OriginalEffect, CorrectionRef, ReasonEdition, ScopedLineage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc99-01-local-src-corrections-reason-rs

New local acceptance (NotRun): Two records share description Adjustment but declared reason IDs differ; round trip both without one replacing the other.

Historical reference LC99-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-01 acceptance (historical unresolved reference) (NotRun). In this module, compare an exact linked mirror with a collapsed or wrong-original mirror. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
