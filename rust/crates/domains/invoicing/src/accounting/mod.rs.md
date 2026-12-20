<!-- Src Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_context.rs`, `accounting_reconciliation.rs`, `accounting_reference.rs`, `accounting_request.rs`, `credit_note_fact.rs`, `invoice_issuance_fact.rs`, `recognition_status.rs`, `reversal_binding.rs`, `settlement_fact.rs`. The pinned owner design declares `src/accounting/mod.rs` at line 1775.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Observation, external settlement, application, updated invoice status and durable posting must track separate evidence. Preserve applied plus unapplied amount and original identity; overpayment is classified separately under approved policy; no collecting or charging. Expose declared child interfaces: `accounting_context.rs`, `accounting_reconciliation.rs`, `accounting_reference.rs`, `accounting_request.rs`, `advance_billing_fact.rs`, `commercial_fact.rs`, `credit_note_fact.rs`, `debit_note_fact.rs`, `deferred_revenue_fact.rs`, `invoice_issuance_fact.rs`, `recognition_status.rs`, `reversal_binding.rs`, `settlement_fact.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `accounting_context.rs`, `accounting_reconciliation.rs`, `accounting_reference.rs`, `accounting_request.rs`, `credit_note_fact.rs`, `invoice_issuance_fact.rs`, `recognition_status.rs`, `reversal_binding.rs`, `settlement_fact.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified observed receipts, actual allocation and independent Accounting evidence
   ↓
Src Accounting interface composition
   ↓
invoice subledger and posting review
~~~

# Scalability

No semantic limit is imposed on eligible accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AllocationConflict`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `ReceiptId`, `ApplicationId`, `OperationId`, `Currency`, `Applied`, `Unapplied`, `PostingReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt. For this module, compare closure over `accounting_context.rs`, `accounting_reconciliation.rs`, `accounting_reference.rs`, `accounting_request.rs`, `credit_note_fact.rs`, `invoice_issuance_fact.rs`, `recognition_status.rs`, `reversal_binding.rs`, `settlement_fact.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
