# currency/amount_binding.rs

## As built, 2027-01-01

An amount bound to its currency and to the basis it is stated on: as entered, in the Book's functional money, or for a report. An amount is never moved from one basis to another by relabelling; a conversion makes a new amount.

| Rule | Where it is tested |
| --- | --- |
| The same figure on another basis or in another currency is another amount | `the_same_figure_on_another_basis_or_in_another_currency_is_another_amount` in this file |

## The design

<!-- Ledger Core amount binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `currency/amount_binding` contract for scoped multi-currency validators. Its source destination, `rust/crates/kernel/ledger-core/src/currency/amount_binding.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind exact amount, currency and basis together before proposing a journal effect. Equal numbers in unequal currencies are not equal Money and cannot establish balance.

# Integration

~~~text
amounts, currency editions and Accounting-approved conversion evidence
   ↓
Ledger Core amount binding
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
