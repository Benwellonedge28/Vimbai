<!-- Src Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `account_purpose_binding.rs`, `accounting_context.rs`, `accounting_dimension_binding.rs`, `accounting_policy_binding.rs`. The pinned owner design declares `src/accounting/mod.rs` at line 1925.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accounting owns what is recognized; durable posting is verified through Ledger Services. Matching totals alone cannot reconcile mislinked source entries. Read exact owner effects and preserve unresolved residuals without replacing history. Expose declared child interfaces: `account_purpose_binding.rs`, `accounting_context.rs`, `accounting_dimension_binding.rs`, `accounting_policy_binding.rs`, `facts/`, `recognition/`, `verification/`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `account_purpose_binding.rs`, `accounting_context.rs`, `accounting_dimension_binding.rs`, `accounting_policy_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified receivable facts and Accounting and Ledger Services evidence
   ↓
Src Accounting interface composition
   ↓
reconciled recognition and source measurements
~~~

# Scalability

No semantic limit is imposed on eligible accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnreconciledSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `JournalIntentRef`, `PostingReceipt`, `OperationId`, `OpenItemId`, `Currency`, `Scope`, `SourceRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation. For this module, compare closure over `account_purpose_binding.rs`, `accounting_context.rs`, `accounting_dimension_binding.rs`, `accounting_policy_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
