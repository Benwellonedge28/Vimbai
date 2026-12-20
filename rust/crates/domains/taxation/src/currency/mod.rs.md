<!-- Currency module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the currency module surface contract for Taxation `currency`. The pinned owner design declares `src/currency/mod.rs` at line 2506.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `authority_exchange_rate_binding.rs`, `conversion_result_binding.rs`, `currency_reconciliation.rs`, `currency_rounding_policy.rs`, `customs_exchange_rate.rs`, `foreign_tax_conversion.rs`, `functional_currency_binding.rs`, `statutory_currency_binding.rs`, `tax_currency_context.rs`, `tax_point_exchange_rate.rs`, `transaction_currency_binding.rs`. Importing them does not activate policy or perform an external action. Verify these unchanged named child design contracts: `authority_exchange_rate_binding.rs`, `conversion_result_binding.rs`, `currency_reconciliation.rs`, `currency_rounding_policy.rs`, `customs_exchange_rate.rs`, `foreign_tax_conversion.rs`, `functional_currency_binding.rs`, `statutory_currency_binding.rs`, `tax_currency_context.rs`, `tax_point_exchange_rate.rs`, `transaction_currency_binding.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
Currency module composition
   ↓
exact tax determination and review
~~~

# Scalability

No semantic limit is imposed on eligible currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Synthetic tax base USD 100, approved fixture rate 0.10 yields USD 10 candidate; missing rate produces UnknownRate, not 0. An explicitly approved zero rate remains a separate outcome. Exercise `authority_exchange_rate_binding.rs`, `conversion_result_binding.rs`, `currency_reconciliation.rs`, `currency_rounding_policy.rs`, `customs_exchange_rate.rs`, `foreign_tax_conversion.rs`, `functional_currency_binding.rs`, `statutory_currency_binding.rs`, `tax_currency_context.rs`, `tax_point_exchange_rate.rs`, `transaction_currency_binding.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
