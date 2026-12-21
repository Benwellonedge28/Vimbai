<!-- Src Financial Position interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assets_section.rs`, `comparative_position.rs`, `equity_section.rs`, `liabilities_section.rs`, `reconciliation_binding.rs`, `statement_of_financial_position.rs`. The pinned owner design declares `src/financial/position/mod.rs` at line 1032.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accounting owns recognition, Ledger Services durable posting evidence, and Treasury settlement references. Convey independently qualified results; report generation never changes a journal, settlement or accounting policy. Expose only declared child interfaces: `assets_section.rs`, `comparative_position.rs`, `equity_section.rs`, `liabilities_section.rs`, `reconciliation_binding.rs`, `statement_of_financial_position.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `assets_section.rs`, `comparative_position.rs`, `equity_section.rs`, `liabilities_section.rs`, `reconciliation_binding.rs`, `statement_of_financial_position.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and independently qualified tax/Treasury evidence
   ↓
Src Financial Position interface composition
   ↓
financial reporting review
~~~

# Scalability

No semantic limit is imposed on eligible financial / position module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StatementUnavailable`, `ReceiptMissing`, `ReconciliationFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementEdition`, `OwnerRef`, `LedgerReceiptRef`, `Scope`, `ExactAmount`, `Currency`, `Period`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance. For this module, compare closure over `assets_section.rs`, `comparative_position.rs`, `equity_section.rs`, `liabilities_section.rs`, `reconciliation_binding.rs`, `statement_of_financial_position.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
