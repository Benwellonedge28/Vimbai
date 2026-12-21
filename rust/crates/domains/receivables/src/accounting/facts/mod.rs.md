<!-- Src Accounting Facts interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assignment_fact.rs`, `customer_credit_fact.rs`, `discount_fact.rs`, `impairment_fact.rs`, `interest_fact.rs`, `recovery_fact.rs`, `settlement_fact.rs`. The pinned owner design declares `src/accounting/facts/mod.rs` at line 1932.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accounting owns what is recognized; durable posting is verified through Ledger Services. Matching totals alone cannot reconcile mislinked source entries. Read exact owner effects and preserve unresolved residuals without replacing history. Expose declared child interfaces: `assignment_fact.rs`, `customer_credit_fact.rs`, `discount_fact.rs`, `impairment_fact.rs`, `interest_fact.rs`, `receivable_adjustment_fact.rs`, `receivable_recognition_fact.rs`, `recovery_fact.rs`, `restructuring_fact.rs`, `settlement_fact.rs`, `write_off_fact.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `assignment_fact.rs`, `customer_credit_fact.rs`, `discount_fact.rs`, `impairment_fact.rs`, `interest_fact.rs`, `recovery_fact.rs`, `settlement_fact.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified receivable facts and Accounting and Ledger Services evidence
   ↓
Src Accounting Facts interface composition
   ↓
reconciled recognition and source measurements
~~~

# Scalability

No semantic limit is imposed on eligible accounting / facts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnreconciledSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `JournalIntentRef`, `PostingReceipt`, `OperationId`, `OpenItemId`, `Currency`, `Scope`, `SourceRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation. For this module, compare closure over `assignment_fact.rs`, `customer_credit_fact.rs`, `discount_fact.rs`, `impairment_fact.rs`, `interest_fact.rs`, `recovery_fact.rs`, `settlement_fact.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
