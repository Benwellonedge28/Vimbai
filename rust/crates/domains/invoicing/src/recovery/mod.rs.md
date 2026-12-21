<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_operation_detection.rs`, `interrupted_adjustment.rs`, `interrupted_billing_run.rs`, `interrupted_invoice_creation.rs`, `interrupted_issuance.rs`, `interrupted_settlement.rs`, `interrupted_subscription_change.rs`, `reconciliation.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_regulatory_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 1675.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Expose declared child interfaces: `duplicate_operation_detection.rs`, `interrupted_adjustment.rs`, `interrupted_billing_run.rs`, `interrupted_invoice_creation.rs`, `interrupted_issuance.rs`, `interrupted_settlement.rs`, `interrupted_subscription_change.rs`, `reconciliation.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_regulatory_outcome.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `duplicate_operation_detection.rs`, `interrupted_adjustment.rs`, `interrupted_billing_run.rs`, `interrupted_invoice_creation.rs`, `interrupted_issuance.rs`, `interrupted_settlement.rs`, `interrupted_subscription_change.rs`, `reconciliation.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_regulatory_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and approved invoice edition
   ↓
Src Recovery interface composition
   ↓
durable recovery and fenced collaboration
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted. For this module, compare closure over `duplicate_operation_detection.rs`, `interrupted_adjustment.rs`, `interrupted_billing_run.rs`, `interrupted_invoice_creation.rs`, `interrupted_issuance.rs`, `interrupted_settlement.rs`, `interrupted_subscription_change.rs`, `reconciliation.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_regulatory_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
