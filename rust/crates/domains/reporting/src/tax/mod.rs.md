<!-- Src Tax interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consumption_tax_report.rs`, `corporate_tax_report.rs`, `deferred_tax_report.rs`, `employment_tax_report.rs`, `income_tax_report.rs`, `tax_disclosure_report.rs`, `tax_jurisdiction_binding.rs`, `tax_period_binding.rs`, `tax_reconciliation_report.rs`, `tax_reporting_context.rs`, `vat_report.rs`, `withholding_tax_report.rs`. The pinned owner design declares `src/tax/mod.rs` at line 1475.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accounting owns recognition, Ledger Services durable posting evidence, and Treasury settlement references. Convey independently qualified results; report generation never changes a journal, settlement or accounting policy. Expose only declared child interfaces: `consumption_tax_report.rs`, `corporate_tax_report.rs`, `deferred_tax_report.rs`, `employment_tax_report.rs`, `income_tax_report.rs`, `tax_disclosure_report.rs`, `tax_jurisdiction_binding.rs`, `tax_period_binding.rs`, `tax_reconciliation_report.rs`, `tax_reporting_context.rs`, `vat_report.rs`, `withholding_tax_report.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `consumption_tax_report.rs`, `corporate_tax_report.rs`, `deferred_tax_report.rs`, `employment_tax_report.rs`, `income_tax_report.rs`, `tax_disclosure_report.rs`, `tax_jurisdiction_binding.rs`, `tax_period_binding.rs`, `tax_reconciliation_report.rs`, `tax_reporting_context.rs`, `vat_report.rs`, `withholding_tax_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and independently qualified tax/Treasury evidence
   ↓
Src Tax interface composition
   ↓
financial reporting review
~~~

# Scalability

No semantic limit is imposed on eligible tax module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StatementUnavailable`, `ReceiptMissing`, `ReconciliationFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementEdition`, `OwnerRef`, `LedgerReceiptRef`, `Scope`, `ExactAmount`, `Currency`, `Period`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance. For this module, compare closure over `consumption_tax_report.rs`, `corporate_tax_report.rs`, `deferred_tax_report.rs`, `employment_tax_report.rs`, `income_tax_report.rs`, `tax_disclosure_report.rs`, `tax_jurisdiction_binding.rs`, `tax_period_binding.rs`, `tax_reconciliation_report.rs`, `tax_reporting_context.rs`, `vat_report.rs`, `withholding_tax_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
