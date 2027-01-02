## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`BalanceKey` (account and currency), `Balances`, `balances_of` and `add_entries`: debits less credits, exactly, per currency. An account back at zero keeps its place, so zero and never moved stay different.

| Rule | Where it is tested |
| --- | --- |
| Kept balances equal the entries' sum | `kept_balances_move_forward_with_only_the_new_entries_and_are_checked_against_the_entries` in `src/tests.rs` |

<!-- Ledger Core running balance; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `balance_integrity/running_balance` contract for balance assurance reader. Its source destination, `rust/crates/kernel/ledger-core/src/balance_integrity/running_balance.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Apply ordered movements exactly once; missing intervals leave subsequent coverage unqualified. Numerical agreement never replaces source identity or complete coverage.

# Integration

~~~text
scoped opening, actual committed movements and observed closing
   ↓
Ledger Core running balance
   ↓
balance assurance reader
~~~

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

**Proposed; NotRun.** LC98-08 acceptance (NotRun). In this module, compare observed zero and missing opening with identical movement and ensure results differ. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-08: Given: Two technically comparable balances both show USD 30 in movements, one with observed zero opening and one with unavailable opening. Expected: First can close to USD 30 if coverage holds; second is unknown, not USD 30. A filtered imbalance does not qualify as a ledger-wide break.
