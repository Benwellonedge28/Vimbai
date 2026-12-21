<!-- Src Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `account_purpose_binding.rs`, `accounting_context.rs`, `creditor_dimension_binding.rs`, `department_dimension_binding.rs`, `obligation_dimension_binding.rs`, `project_dimension_binding.rs`. The pinned owner design declares `src/accounting/mod.rs` at line 1763.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

AP evidence is not Accounting recognition; a verified posting receipt is independent of settlement. Accrual estimates must be distinguished from issued bills, with evidenced reversals and match references preventing duplicate liability. Expose declared child interfaces: `account_purpose_binding.rs`, `accounting_context.rs`, `creditor_dimension_binding.rs`, `department_dimension_binding.rs`, `facts/`, `obligation_dimension_binding.rs`, `project_dimension_binding.rs`, `recognition/`, `reconciliation/`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `account_purpose_binding.rs`, `accounting_context.rs`, `creditor_dimension_binding.rs`, `department_dimension_binding.rs`, `obligation_dimension_binding.rs`, `project_dimension_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified obligation and independent Accounting/Ledger Services evidence
   ↓
Src Accounting interface composition
   ↓
recognized payable and reconciled control account
~~~

# Scalability

No semantic limit is imposed on eligible accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `ReceiptUnknown`, `DuplicateExposure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `ObligationId`, `RecognitionPolicy`, `JournalIntentRef`, `PostingReceipt`, `ExactAmount`, `Currency`, `ReconciliationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation. For this module, compare closure over `account_purpose_binding.rs`, `accounting_context.rs`, `creditor_dimension_binding.rs`, `department_dimension_binding.rs`, `obligation_dimension_binding.rs`, `project_dimension_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
