<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `adjustment_guard.rs`, `conflict_classification.rs`, `customer_uniqueness_guard.rs`, `expected_version.rs`, `invoice_number_guard.rs`, `invoice_revision_guard.rs`, `issuance_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_generation_guard.rs`, `subscription_change_guard.rs`, `usage_aggregation_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 1641.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Qualify atomic receipt and effects under owning persistence. Offline candidates stay provisional; current approval and exact edition must validate before issuing or applying. Unknown outcomes resolve using original identity, with no duplicate charge/application. Expose declared child interfaces: `adjustment_guard.rs`, `conflict_classification.rs`, `customer_uniqueness_guard.rs`, `expected_version.rs`, `invoice_number_guard.rs`, `invoice_revision_guard.rs`, `issuance_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_generation_guard.rs`, `settlement_allocation_guard.rs`, `subscription_change_guard.rs`, `usage_aggregation_guard.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `adjustment_guard.rs`, `conflict_classification.rs`, `customer_uniqueness_guard.rs`, `expected_version.rs`, `invoice_number_guard.rs`, `invoice_revision_guard.rs`, `issuance_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_generation_guard.rs`, `subscription_change_guard.rs`, `usage_aggregation_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operation and approved invoice edition
   ↓
Src Concurrency composition boundary
   ↓
durable recovery and fenced collaboration
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `InvoiceId`, `ExpectedRevision`, `Fence`, `StoreReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted. Exercise the composition with the verified neighboring interfaces `adjustment_guard.rs`, `conflict_classification.rs`, `customer_uniqueness_guard.rs`, `expected_version.rs`, `invoice_number_guard.rs`, `invoice_revision_guard.rs`, `issuance_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_generation_guard.rs`, `subscription_change_guard.rs`, `usage_aggregation_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
