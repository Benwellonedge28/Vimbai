# src/corrections/correction_reference.rs

## As built, 2027-01-01

A correction keeps three identities apart: the original, the correction proposed, and the successor a store confirmed. A proposal with no confirmation leaves the successor absent.

| Rule | Where it is tested |
| --- | --- |
| A proposed correction has no successor until confirmed | `a_proposed_correction_has_no_successor_until_confirmed` in this file |

## The design

# Ownership

This file owns the Ledger Core `corrections/correction_reference` contract for correction predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/corrections/correction_reference.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 971; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use separate original, proposed correction and durable successor IDs, with typed relationship semantics.

A correction is a separate linked effect, never a change to original history.

Reconciliation rule: Correction history stores original ID and proposed successor independently of confirmed durable successor.

# Integration

```text
immutable original and independently proposed correction
   ↓
rust/crates/kernel/ledger-core/src/corrections/correction_reference.rs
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

## lc99-01-local-src-corrections-correction-reference-rs

New local acceptance (NotRun): A fixture has original J1 and proposed C1 without successor receipt; preserve original J1, candidate C1, durable successor absent.

Historical reference LC99-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-01 acceptance (historical unresolved reference) (NotRun). In this module, compare an exact linked mirror with a collapsed or wrong-original mirror. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
