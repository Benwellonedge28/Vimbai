# src/balance_integrity/control_totals.rs

## As built, 2027-01-01

A subsidiary ledger against its control account. Equal figures count only when the subsidiary's list of members is complete; a difference is given exactly.

| Rule | Where it is tested |
| --- | --- |
| Equal totals over an incomplete list do not agree | `equal_totals_over_an_incomplete_list_do_not_agree` in this file |

## The design

<!-- Ledger Core control totals; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `balance_integrity/control_totals` contract for balance assurance reader. Its source destination, `rust/crates/kernel/ledger-core/src/balance_integrity/control_totals.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compare exact scoped totals while separately qualifying complete member relationship evidence. Numerical agreement never replaces source identity or complete coverage.

# Integration

~~~text
scoped opening, actual committed movements and observed closing
   ↓
Ledger Core control totals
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
