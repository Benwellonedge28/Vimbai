# currency/functional_currency.rs

## As built, 2027-01-01

The money a Book keeps its accounts in, and from which day. A Book that changes its money keeps the earlier one for the days before the change; a day before any is set has none, and is refused rather than given a default.

| Rule | Where it is tested |
| --- | --- |
| Each day is in the money the book kept then | `each_day_is_in_the_money_the_book_kept_then` in this file |

## The design

<!-- Ledger Core functional currency; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `currency/functional_currency` contract for scoped multi-currency validators. Its source destination, `rust/crates/kernel/ledger-core/src/currency/functional_currency.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require authorised entity/book functional currency edition at the effective date. Equal numbers in unequal currencies are not equal Money and cannot establish balance.

# Integration

~~~text
amounts, currency editions and Accounting-approved conversion evidence
   ↓
Ledger Core functional currency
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
