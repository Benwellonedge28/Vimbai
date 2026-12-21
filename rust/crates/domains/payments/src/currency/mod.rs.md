# Ownership

This file owns the currency module surface contract for Payments `currency`. The planned target `src/currency/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1482.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `conversion_fee_binding.rs`, `converted_amount_binding.rs`, `cross_currency_payment.rs`, `cross_currency_refund.rs`, `currency_reconciliation.rs`, `exchange_rate_binding.rs`, `exchange_rate_evidence.rs`, `functional_currency_binding.rs`, `original_currency.rs`, `payment_currency.rs`, `presentation_currency_binding.rs`, `realised_difference_binding.rs`, `settlement_currency.rs`. Import is inert and cannot approve or move money.

Payment currency and original currency remain distinct when independent conversion evidence is incomplete; no default exchange rate can be substituted.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
currency module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Observation P1 has USD20 original and EUR presentation amount absent. The view preserves USD20 and missing EUR conversion rather than displaying EUR20 or zero.

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
