<!-- Src Trade Finance Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src trade finance evaluation module surface and declared child composition, including `collateral_binding.rs`, `counterparty_risk_binding.rs`, `country_risk_binding.rs`, `currency_exposure_binding.rs`, `fee_schedule.rs`, `financing_cost.rs`, `instrument_comparison.rs`, `provider_quotation.rs`. The pinned owner design declares `src/trade_finance/evaluation/mod.rs` at line 1015.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `collateral_binding.rs`, `counterparty_risk_binding.rs`, `country_risk_binding.rs`, `currency_exposure_binding.rs`, `fee_schedule.rs`, `financing_cost.rs`, `instrument_comparison.rs`, `provider_quotation.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `collateral_binding.rs`, `counterparty_risk_binding.rs`, `country_risk_binding.rs`, `currency_exposure_binding.rs`, `fee_schedule.rs`, `financing_cost.rs`, `instrument_comparison.rs`, `provider_quotation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved financing terms and verified external records
   ↓
Src Trade Finance Evaluation composition boundary
   ↓
Finance scenario review and Treasury observations
~~~

# Scalability

No semantic limit is imposed on eligible trade finance / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. Exercise the composition with the verified neighboring interfaces `collateral_binding.rs`, `counterparty_risk_binding.rs`, `country_risk_binding.rs`, `currency_exposure_binding.rs`, `fee_schedule.rs`, `financing_cost.rs`, `instrument_comparison.rs`, `provider_quotation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
