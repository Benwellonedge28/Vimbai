<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_reversed.rs`, `receipt_allocated.rs`, `reconciliation_completed.rs`. The pinned owner design declares `src/events/mod.rs` at line 2756.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. Expose declared child interfaces: `allocation_reversed.rs`, `allowance_recognised.rs`, `arrangement_approved.rs`, `bad_debt_recovered.rs`, `credit_limit_changed.rs`, `credit_limit_established.rs`, `debtor_registered.rs`, `discrepancy_detected.rs`, `dispute_registered.rs`, `impairment_assessed.rs`, `payment_promise_recorded.rs`, `publication_binding.rs`, `receipt_allocated.rs`, `receipt_confirmed.rs`, `receipt_registered.rs`, `receivable_adjusted.rs`, `receivable_assigned.rs`, `receivable_event.rs`, `receivable_overdue.rs`, `receivable_recognised.rs`, `receivable_reopened.rs`, `receivable_restructured.rs`, `receivable_settled.rs`, `receivable_written_off.rs`, `reconciliation_completed.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `allocation_reversed.rs`, `receipt_allocated.rs`, `reconciliation_completed.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Events interface composition
   ↓
durable receivable replay and authorized synchronization
~~~

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again. For this module, compare closure over `allocation_reversed.rs`, `receipt_allocated.rs`, `reconciliation_completed.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
