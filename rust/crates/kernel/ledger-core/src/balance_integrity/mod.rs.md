## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `running_balance`, `snapshot_contract` and `verification`. A kept balance is derived, never a source of truth. The other files of this module are not built yet.

# Ownership

This file owns the Ledger Core `balance_integrity/mod` contract for balance assurance reader. Its source destination, `rust/crates/kernel/ledger-core/src/balance_integrity/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 936; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose balance invariants without maintaining caches, charts or reporting layouts.

Numerical agreement never replaces source identity or complete coverage.

Reconciliation rule: Balance-integrity composition preserves per-currency exact observed amounts, independent member coverage and result grade as separate read outputs. Direct child contracts: `balance_reference.rs`, `closing_balance.rs`, `conservation.rs`, `control_totals.rs`, `discrepancy.rs`, `exact_delta.rs`, `movement.rs`, `opening_balance.rs`, `projection_contract.rs`, `running_balance.rs`, `snapshot_contract.rs`, `trial_balance_constraints.rs`, `verification.rs`.

# Integration

```text
scoped opening, actual committed movements and observed closing
   ↓
rust/crates/kernel/ledger-core/src/balance_integrity/mod.rs
   ↓
balance assurance reader
```

Logical typed contract: BalanceRef, OpeningCut, MovementIds, ExactDelta, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped balance integrity work. Accumulate exact scoped movements once by stable ID with continuation under one cut. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Accumulate exact scoped movements once by stable ID with continuation under one cut. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownOpening, IncomparableCut, Residual. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BalanceRef, OpeningCut, MovementIds, ExactDelta, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC98-08` (NotRun), exact verified owner master line 2535; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic views both total USD 10 but one missing a constituent reference; return numeric agreement and coverage mismatch.

[LC98-08 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare observed zero and missing opening with identical movement and ensure results differ. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
