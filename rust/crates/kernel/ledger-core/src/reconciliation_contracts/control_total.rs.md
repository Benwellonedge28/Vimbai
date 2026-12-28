> **Do not create this Rust file.** `src/balance_integrity/control_totals.rs` does this job ([specification](../balance_integrity/control_totals.rs.md)). Every requirement below applies there. Reason:
> [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md), "How the two halves fit together".

# Ownership

This file owns the Ledger Core `reconciliation_contracts/control_total` contract for Ledger Services reconciliation. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/reconciliation_contracts/control_total.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1459; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Distinguish matched total and verified membership; zero residual alone is not a closed break.

Equal aggregates cannot establish scope, relationship membership or evidence coverage.

Reconciliation rule: Matching amount totals and matching constituent identity coverage are separate predicate outcomes.

# Integration

```text
independent source balances and compatible cut evidence
   ↓
rust/crates/kernel/ledger-core/src/reconciliation_contracts/control_total.rs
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

## lc99-06-local-src-reconciliation-contracts-control-total-rs

New local acceptance (NotRun): Two synthetic same-currency populations total 20, but each contains a differently identified member; report numeric match and membership mismatch.

Historical reference LC99-06 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-06 acceptance (historical unresolved reference) (NotRun). In this module, change a member linkage without changing the exact total, then compare qualifications. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
