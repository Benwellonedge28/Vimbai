<!-- Src Currency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contractual_currency.rs`, `cross_currency_settlement.rs`, `currency_reconciliation.rs`, `exchange_rate_binding.rs`, `exchange_rate_evidence.rs`, `functional_currency_binding.rs`, `historical_rate_binding.rs`, `presentation_currency_binding.rs`, `realised_exchange_difference.rs`, `receivable_currency.rs`, `remeasurement_binding.rs`, `settlement_currency.rs`, `unrealised_exchange_difference.rs`. The pinned owner design declares `src/currency/mod.rs` at line 1847.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Expose declared child interfaces: `contractual_currency.rs`, `cross_currency_settlement.rs`, `currency_reconciliation.rs`, `exchange_rate_binding.rs`, `exchange_rate_evidence.rs`, `functional_currency_binding.rs`, `historical_rate_binding.rs`, `presentation_currency_binding.rs`, `realised_exchange_difference.rs`, `receivable_currency.rs`, `remeasurement_binding.rs`, `settlement_currency.rs`, `unrealised_exchange_difference.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `contractual_currency.rs`, `cross_currency_settlement.rs`, `currency_reconciliation.rs`, `exchange_rate_binding.rs`, `exchange_rate_evidence.rs`, `functional_currency_binding.rs`, `historical_rate_binding.rs`, `presentation_currency_binding.rs`, `realised_exchange_difference.rs`, `receivable_currency.rs`, `remeasurement_binding.rs`, `settlement_currency.rs`, `unrealised_exchange_difference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified contract terms and reviewed source observations
   ↓
Src Currency interface composition
   ↓
bounded exposure and terms review
~~~

# Scalability

No semantic limit is imposed on eligible currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1. For this module, compare closure over `contractual_currency.rs`, `cross_currency_settlement.rs`, `currency_reconciliation.rs`, `exchange_rate_binding.rs`, `exchange_rate_evidence.rs`, `functional_currency_binding.rs`, `historical_rate_binding.rs`, `presentation_currency_binding.rs`, `realised_exchange_difference.rs`, `receivable_currency.rs`, `remeasurement_binding.rs`, `settlement_currency.rs`, `unrealised_exchange_difference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
