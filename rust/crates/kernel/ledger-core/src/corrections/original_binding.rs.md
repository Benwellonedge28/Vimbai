# src/corrections/original_binding.rs

## As built, 2027-01-01

A correction names the exact entry it corrects: its Book, its id and the commitment it was stamped with. A correction compared against an entry that was changed, or from another Book, is refused.

| Rule | Where it is tested |
| --- | --- |
| A correction binds to the stamped original and nothing else | `a_correction_binds_to_the_stamped_original_and_nothing_else` in this file |

## The design

# Ownership

This file owns the Ledger Core `corrections/original_binding` contract for correction predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/corrections/original_binding.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 973; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require scope, original immutable entry version and durable effect identity before comparing a correction.

A correction is a separate linked effect, never a change to original history.

Reconciliation rule: An observed correction reference retains original immutable identity and source edition separately from the proposed successor descriptor.

# Integration

```text
immutable original and independently proposed correction
   ↓
rust/crates/kernel/ledger-core/src/corrections/original_binding.rs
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

Historical named case `LC99-01` (NotRun), exact verified owner master line 2493; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic correction C references original J version 2 while comparison expects J version 1; report mismatch and preserve both references.

[LC99-01 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare an exact linked mirror with a collapsed or wrong-original mirror. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
