# src/reconciliation_contracts/verification.rs

## As built, 2027-01-01

A reconciliation is checked for identity, amount, coverage and open exceptions, each apart. A zero difference does not hide a record that was never seen.

| Rule | Where it is tested |
| --- | --- |
| A zero difference with a record unseen is not settled | `a_zero_difference_with_a_record_unseen_is_not_settled` in this file |

## The design

# Ownership

This file owns the Ledger Core `reconciliation_contracts/verification` contract for Ledger Services reconciliation. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/reconciliation_contracts/verification.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1468; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Check identity, compatible numerical values, coverage and unresolved exceptions separately.

Equal aggregates cannot establish scope, relationship membership or evidence coverage.

Reconciliation rule: A zero residual cannot obscure a distinct missing constituent or unresolved comparison reason.

# Integration

```text
independent source balances and compatible cut evidence
   ↓
rust/crates/kernel/ledger-core/src/reconciliation_contracts/verification.rs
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

## lc99-06-local-src-reconciliation-contracts-verification-rs

New local acceptance (NotRun): A fixture yields zero amount discrepancy but one expected member not observed; report incomplete identity coverage and zero residual separately.

Historical reference LC99-06 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-06 acceptance (historical unresolved reference) (NotRun). In this module, change a member linkage without changing the exact total, then compare qualifications. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
