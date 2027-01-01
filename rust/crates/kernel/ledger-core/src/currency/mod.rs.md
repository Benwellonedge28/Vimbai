# currency/mod.rs

## As built, 2027-01-01

Which money an amount is in. Amounts in different currencies are never added or compared as equal.

## The design

# Ownership

This file owns the Ledger Core `currency/mod` contract for scoped multi-currency validators. Its source destination, `rust/crates/kernel/ledger-core/src/currency/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 803; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose currency qualification and conservation requirements without supplying exchange rates or changing money.

Equal numbers in unequal currencies are not equal Money and cannot establish balance.

Reconciliation rule: Currency reference facade preserves exact currency-tag identity and comparison basis separately from observed numeric magnitude. Direct child contracts: `amount_binding.rs`, `balance_constraints.rs`, `conversion_evidence.rs`, `denomination.rs`, `functional_currency.rs`, `rate_reference.rs`, `rate_version.rs`, `reference.rs`, `reporting_currency.rs`, `revaluation_constraints.rs`, `rounding_constraints.rs`, `settlement_constraints.rs`, `transaction_currency.rs`, `verification.rs`.

# Integration

```text
amounts, currency editions and Accounting-approved conversion evidence
   ↓
rust/crates/kernel/ledger-core/src/currency/mod.rs
   ↓
scoped multi-currency validators
```

Logical typed contract: CurrencyRef, ExactValue, Basis, RateRef, RoundingPolicy. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

Historical named case `LC98-05` (NotRun), exact verified owner master line 2529; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Two amounts both 10 tagged USD and EUR remain distinct typed values, and their comparison reports incompatible currency context.

[LC98-05 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, replace a required currency and conversion version with an otherwise equal numeric result. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
