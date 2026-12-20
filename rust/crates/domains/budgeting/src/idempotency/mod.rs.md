<!-- Src Idempotency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_operation_identity.rs`, `authoritative_receipt_lookup.rs`, `budget_effect_reconciliation.rs`, `budget_operation_identity.rs`, `commitment_operation_identity.rs`, `conflicting_payload.rs`, `duplicate_request.rs`, `expenditure_operation_identity.rs`, `forecast_execution_identity.rs`, `interrupted_allocation.rs`, `interrupted_budget_operation.rs`, `interrupted_commitment.rs`, `interrupted_forecast.rs`, `interrupted_transfer.rs`, `operation_receipt.rs`, `orphaned_reservation.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `reservation_operation_identity.rs`, `transfer_operation_identity.rs`, `uncertain_financial_commit.rs`. The pinned owner design declares `src/idempotency/mod.rs` at line 2666.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Expose declared child interfaces: `allocation_operation_identity.rs`, `authoritative_receipt_lookup.rs`, `budget_effect_reconciliation.rs`, `budget_operation_identity.rs`, `commitment_operation_identity.rs`, `conflicting_payload.rs`, `duplicate_request.rs`, `expenditure_operation_identity.rs`, `forecast_execution_identity.rs`, `interrupted_allocation.rs`, `interrupted_budget_operation.rs`, `interrupted_commitment.rs`, `interrupted_forecast.rs`, `interrupted_transfer.rs`, `operation_receipt.rs`, `orphaned_reservation.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `reservation_operation_identity.rs`, `transfer_operation_identity.rs`, `uncertain_financial_commit.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `allocation_operation_identity.rs`, `authoritative_receipt_lookup.rs`, `budget_effect_reconciliation.rs`, `budget_operation_identity.rs`, `commitment_operation_identity.rs`, `conflicting_payload.rs`, `duplicate_request.rs`, `expenditure_operation_identity.rs`, `forecast_execution_identity.rs`, `interrupted_allocation.rs`, `interrupted_budget_operation.rs`, `interrupted_commitment.rs`, `interrupted_forecast.rs`, `interrupted_transfer.rs`, `operation_receipt.rs`, `orphaned_reservation.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `reservation_operation_identity.rs`, `transfer_operation_identity.rs`, `uncertain_financial_commit.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Idempotency interface composition
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. For this module, compare closure over `allocation_operation_identity.rs`, `authoritative_receipt_lookup.rs`, `budget_effect_reconciliation.rs`, `budget_operation_identity.rs`, `commitment_operation_identity.rs`, `conflicting_payload.rs`, `duplicate_request.rs`, `expenditure_operation_identity.rs`, `forecast_execution_identity.rs`, `interrupted_allocation.rs`, `interrupted_budget_operation.rs`, `interrupted_commitment.rs`, `interrupted_forecast.rs`, `interrupted_transfer.rs`, `operation_receipt.rs`, `orphaned_reservation.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `reservation_operation_identity.rs`, `transfer_operation_identity.rs`, `uncertain_financial_commit.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
