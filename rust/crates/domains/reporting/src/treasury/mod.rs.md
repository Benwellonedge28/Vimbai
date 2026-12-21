<!-- Src Treasury interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_forecast_report.rs`, `cash_position_report.rs`, `concentration_report.rs`, `credit_risk_report.rs`, `currency_exposure_report.rs`, `debt_maturity_report.rs`, `funding_report.rs`, `interest_exposure_report.rs`, `liquidity_report.rs`, `liquidity_risk_report.rs`, `market_risk_report.rs`, `operational_risk_report.rs`, `risk_mitigation_report.rs`, `risk_register_report.rs`, `risk_report_context.rs`, `scenario_risk_report.rs`, `stress_test_report.rs`, `treasury_exception_report.rs`. The pinned owner design declares `src/treasury/mod.rs` at line 1253.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accounting owns recognition, Ledger Services durable posting evidence, and Treasury settlement references. Convey independently qualified results; report generation never changes a journal, settlement or accounting policy. Expose only declared child interfaces: `cash_forecast_report.rs`, `cash_position_report.rs`, `concentration_report.rs`, `credit_risk_report.rs`, `currency_exposure_report.rs`, `debt_maturity_report.rs`, `funding_report.rs`, `interest_exposure_report.rs`, `liquidity_report.rs`, `liquidity_risk_report.rs`, `market_risk_report.rs`, `operational_risk_report.rs`, `risk_mitigation_report.rs`, `risk_register_report.rs`, `risk_report_context.rs`, `scenario_risk_report.rs`, `stress_test_report.rs`, `treasury_exception_report.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `cash_forecast_report.rs`, `cash_position_report.rs`, `concentration_report.rs`, `credit_risk_report.rs`, `currency_exposure_report.rs`, `debt_maturity_report.rs`, `funding_report.rs`, `interest_exposure_report.rs`, `liquidity_report.rs`, `liquidity_risk_report.rs`, `market_risk_report.rs`, `operational_risk_report.rs`, `risk_mitigation_report.rs`, `risk_register_report.rs`, `risk_report_context.rs`, `scenario_risk_report.rs`, `stress_test_report.rs`, `treasury_exception_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and independently qualified tax/Treasury evidence
   ↓
Src Treasury interface composition
   ↓
financial reporting review
~~~

# Scalability

No semantic limit is imposed on eligible treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StatementUnavailable`, `ReceiptMissing`, `ReconciliationFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementEdition`, `OwnerRef`, `LedgerReceiptRef`, `Scope`, `ExactAmount`, `Currency`, `Period`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance. For this module, compare closure over `cash_forecast_report.rs`, `cash_position_report.rs`, `concentration_report.rs`, `credit_risk_report.rs`, `currency_exposure_report.rs`, `debt_maturity_report.rs`, `funding_report.rs`, `interest_exposure_report.rs`, `liquidity_report.rs`, `liquidity_risk_report.rs`, `market_risk_report.rs`, `operational_risk_report.rs`, `risk_mitigation_report.rs`, `risk_register_report.rs`, `risk_report_context.rs`, `scenario_risk_report.rs`, `stress_test_report.rs`, `treasury_exception_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
