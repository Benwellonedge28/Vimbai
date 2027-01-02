## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `reversal`. Adjustment, reclassification and restatement are not built yet.

# Ownership

This file owns the Ledger Core `corrections/mod` contract for correction predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/corrections/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:970](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L970).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose pure correction records and original binding; no record mutation or authority issuance.

A correction is a separate linked effect, never a change to original history.

**File-specific invariant:** Combine supplied correction, reversal, adjustment, restatement and classification references with original identity and exact effect binding. No mutation or posting. Direct owner-local child contracts: `adjustment/mod.rs.md`, `correction_reference.rs.md`, `original_binding.rs.md`, `reason.rs.md`, `reclassification/mod.rs.md`, `restatement/mod.rs.md`, `reversal/mod.rs.md`.

# Integration

```text
immutable original and independently proposed correction
   ↓
rust/crates/kernel/ledger-core/src/corrections/mod.rs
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

[LC99-01 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare an exact linked mirror with a collapsed or wrong-original mirror. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Toy original and two purported mirrors have identical aggregates; only exact original multiset qualifies, second with wrong source ID fails.

Original acceptance trace: `LC99-01`. This is design qualification only; execution and owner acceptance remain NotRun.
