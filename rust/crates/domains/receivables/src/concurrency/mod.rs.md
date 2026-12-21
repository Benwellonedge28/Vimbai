<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `adjustment_identity_guard.rs`, `allocation_capacity_guard.rs`, `allowance_coverage_guard.rs`, `conflict_classification.rs`, `credit_limit_guard.rs`, `debtor_version_guard.rs`, `expected_version.rs`, `exposure_reservation_guard.rs`, `impairment_version_guard.rs`, `operation_identity.rs`, `receipt_capacity_guard.rs`, `receivable_version_guard.rs`, `reconciliation_binding.rs`, `recovery_capacity_guard.rs`, `write_off_capacity_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2528.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. Expose declared child interfaces: `adjustment_identity_guard.rs`, `allocation_capacity_guard.rs`, `allowance_coverage_guard.rs`, `conflict_classification.rs`, `credit_limit_guard.rs`, `debtor_version_guard.rs`, `expected_version.rs`, `exposure_reservation_guard.rs`, `impairment_version_guard.rs`, `operation_identity.rs`, `receipt_capacity_guard.rs`, `receivable_version_guard.rs`, `reconciliation_binding.rs`, `recovery_capacity_guard.rs`, `settlement_identity_guard.rs`, `write_off_capacity_guard.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `adjustment_identity_guard.rs`, `allocation_capacity_guard.rs`, `allowance_coverage_guard.rs`, `conflict_classification.rs`, `credit_limit_guard.rs`, `debtor_version_guard.rs`, `expected_version.rs`, `exposure_reservation_guard.rs`, `impairment_version_guard.rs`, `operation_identity.rs`, `receipt_capacity_guard.rs`, `receivable_version_guard.rs`, `reconciliation_binding.rs`, `recovery_capacity_guard.rs`, `write_off_capacity_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Concurrency composition boundary
   ↓
durable receivable replay and authorized synchronization
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again. Exercise the composition with the verified neighboring interfaces `adjustment_identity_guard.rs`, `allocation_capacity_guard.rs`, `allowance_coverage_guard.rs`, `conflict_classification.rs`, `credit_limit_guard.rs`, `debtor_version_guard.rs`, `expected_version.rs`, `exposure_reservation_guard.rs`, `impairment_version_guard.rs`, `operation_identity.rs`, `receipt_capacity_guard.rs`, `receivable_version_guard.rs`, `reconciliation_binding.rs`, `recovery_capacity_guard.rs`, `write_off_capacity_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
