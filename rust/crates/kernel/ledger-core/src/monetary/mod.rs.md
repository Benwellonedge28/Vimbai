## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `precision`.

# Ownership

This file owns the Ledger Core `monetary/mod` contract for canonical arithmetic validators. Its source destination, `rust/crates/kernel/ledger-core/src/monetary/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:740](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L740).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose exact Money validation and conservation without creating a second numerical library.

No rounding, presentation format or partial coverage may rewrite exact amounts.

**File-specific invariant:** Compose Common exact amounts, explicit precision, rounding policy and residual metadata; no independent decimal engine. Direct owner-local child contracts: `allocation/mod.rs.md`, `amount_validation.rs.md`, `comparison.rs.md`, `conservation.rs.md`, `contract.rs.md`, `exact_totals.rs.md`, `precision/mod.rs.md`, `rounding/mod.rs.md`, `sign.rs.md`.

# Integration

```text
Common exact Money and explicit measurement context
   ↓
rust/crates/kernel/ledger-core/src/monetary/mod.rs
   ↓
canonical arithmetic validators
```

Logical typed contract: ExactAmount, UnitOrCurrency, MeasurementBasis, MovementSide. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped monetary work. Budget work and value decoding without substituting float or zero. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Budget work and value decoding without substituting float or zero. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownAmount, IncompatibleBasis, ConservationFailure. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExactAmount, UnitOrCurrency, MeasurementBasis, MovementSide. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-05 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare close exact values, explicit zero and missing, retaining all three distinctions. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Toy exact USD .000000000001 versus zero and missing, distinct outputs including unknown and explicit zero.

Original acceptance trace: `LC98-05`. This is design qualification only; execution and owner acceptance remain NotRun.
