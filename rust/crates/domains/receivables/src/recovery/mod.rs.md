<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `interrupted_adjustment.rs`, `interrupted_allocation.rs`, `interrupted_allowance_recognition.rs`, `interrupted_assignment.rs`, `interrupted_bad_debt_recovery.rs`, `interrupted_credit_reservation.rs`, `interrupted_impairment_assessment.rs`, `interrupted_origination.rs`, `interrupted_receipt_registration.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2597.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. Expose declared child interfaces: `interrupted_adjustment.rs`, `interrupted_allocation.rs`, `interrupted_allowance_recognition.rs`, `interrupted_assignment.rs`, `interrupted_bad_debt_recovery.rs`, `interrupted_credit_reservation.rs`, `interrupted_impairment_assessment.rs`, `interrupted_origination.rs`, `interrupted_receipt_registration.rs`, `interrupted_write_off.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `interrupted_adjustment.rs`, `interrupted_allocation.rs`, `interrupted_allowance_recognition.rs`, `interrupted_assignment.rs`, `interrupted_bad_debt_recovery.rs`, `interrupted_credit_reservation.rs`, `interrupted_impairment_assessment.rs`, `interrupted_origination.rs`, `interrupted_receipt_registration.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Recovery interface composition
   ↓
durable receivable replay and authorized synchronization
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again. For this module, compare closure over `interrupted_adjustment.rs`, `interrupted_allocation.rs`, `interrupted_allowance_recognition.rs`, `interrupted_assignment.rs`, `interrupted_bad_debt_recovery.rs`, `interrupted_credit_reservation.rs`, `interrupted_impairment_assessment.rs`, `interrupted_origination.rs`, `interrupted_receipt_registration.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
