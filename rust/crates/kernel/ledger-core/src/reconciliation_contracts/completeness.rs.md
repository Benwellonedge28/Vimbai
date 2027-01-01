# src/reconciliation_contracts/completeness.rs

## As built, 2027-01-01

Whether a reconciliation covered everything: the records expected and the records seen are compared one by one. Matching totals over partly different sets do not make it complete.

| Rule | Where it is tested |
| --- | --- |
| Swapped records are found though the count is the same | `swapped_records_are_found_though_the_count_is_the_same` in this file |

## The design

<!-- Completeness owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `reconciliation_contracts/completeness` contract for Ledger Services reconciliation. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/reconciliation_contracts/completeness.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/reconciliation_contracts/completeness.rs` at line 1464.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Inspect expected and observed sets independently and retain intervals or records not qualified. Equal aggregates cannot establish scope, relationship membership or evidence coverage.

# Integration

~~~text
independent source balances and compatible cut evidence
   ↓
Completeness owner evidence
   ↓
Ledger Services reconciliation
~~~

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

**Proposed; NotRun.** Given: Control and subsidiary figures both equal USD 120, but an expected supplier identity was substituted. Expected: Keep zero residual and expose mismatch/unknown coverage separately. No reconciled grade until the exact membership reconciles. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
