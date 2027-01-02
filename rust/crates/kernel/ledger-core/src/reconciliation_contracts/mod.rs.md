# src/reconciliation_contracts/mod.rs

## As built, 2027-01-01

References for reconciling a subsidiary ledger to its control account. Accounting does the reconciling.

## The design

# Ownership

This file owns the Ledger Core `reconciliation_contracts/mod` contract for Ledger Services reconciliation. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/reconciliation_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1456; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish exact comparison predicates; Ledger Services performs read and session orchestration.

Equal aggregates cannot establish scope, relationship membership or evidence coverage.

Reconciliation rule: Pure reconciliation comparison facade reports numeric agreement, identity coverage and unresolved references independently. Direct child contracts: `balance_evidence.rs`, `completeness.rs`, `control_account_reference.rs`, `control_total.rs`, `discrepancy.rs`, `history_comparison.rs`, `intercompany_evidence.rs`, `matching_evidence.rs`, `movement_evidence.rs`, `projection_evidence.rs`, `subsidiary_reference.rs`, `verification.rs`.

# Integration

```text
independent source balances and compatible cut evidence
   ↓
rust/crates/kernel/ledger-core/src/reconciliation_contracts/mod.rs
   ↓
Ledger Services reconciliation
```

Logical typed contract: ScopedCutPair, ExactMoney, EvidenceOwner, MatchDisposition. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped reconciliation contracts work. Compare complete scoped ranges incrementally and preserve unresolved dispositions. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Compare complete scoped ranges incrementally and preserve unresolved dispositions. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompleteCoverage, IdentityMismatch, IncompatibleBasis. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ScopedCutPair, ExactMoney, EvidenceOwner, MatchDisposition. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC99-06` (NotRun), exact verified owner master line 2503; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic sets total 20 but expected member A replaced by B; output numeric agreement and mismatched membership.

[LC99-06 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, change a member linkage without changing the exact total, then compare qualifications. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
