# currency/settlement_constraints.rs

## As built, 2027-01-01

Whether an amount owed has been settled. Settlement needs evidence that money moved, named by its owner; an allocation that merely adds up to the amount is not proof it was paid.

| Rule | Where it is tested |
| --- | --- |
| An allocation that adds up without evidence is not a settlement | `an_allocation_that_adds_up_without_evidence_is_not_a_settlement` in this file |

## The design

<!-- Ledger Core settlement constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `currency/settlement_constraints` contract for scoped multi-currency validators. Its source destination, `rust/crates/kernel/ledger-core/src/currency/settlement_constraints.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Preserve source execution evidence and posted allocation separately; apparent equivalent value is not proof of settlement. Equal numbers in unequal currencies are not equal Money and cannot establish balance.

# Integration

~~~text
amounts, currency editions and Accounting-approved conversion evidence
   ↓
Ledger Core settlement constraints
   ↓
scoped multi-currency validators
~~~

# Scalability

No semantic limit is imposed on eligible scoped currency work. Group only compatible values and report partial or unsupported groups explicitly. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Group only compatible values and report partial or unsupported groups explicitly. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownRate, CurrencyMismatch, MissingBasis. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CurrencyRef, ExactValue, Basis, RateRef, RoundingPolicy. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-05 acceptance (NotRun). In this module, replace a required currency and conversion version with an otherwise equal numeric result. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-05: Given: A debit USD 20 equals a credit EUR 20 numerically, with no approved valuation basis. In another fixture the conversion rate is absent. Expected: Neither qualifies as balanced without supported currency-group evidence; missing rate never defaults to one.
