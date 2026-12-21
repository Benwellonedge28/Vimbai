# Ownership

This file owns the storage module surface contract for Notifications `storage`. The planned target `src/storage/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 2471.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `checkpoint_record.rs`, `delivery_attempt_record.rs`, `delivery_receipt_record.rs`, `delivery_record.rs`, `digest_record.rs`, `inbox_entry_record.rs`, `index_requirements.rs`, `notification_record.rs`, `preference_record.rs`, `recipient_copy_record.rs`, `repository_contract.rs`, `schedule_record.rs`, `storage_verification.rs`, `subscription_record.rs`, `template_record.rs`, `template_revision_record.rs`, `transaction_binding.rs`. Import does not render, publish, transmit or grant access.

Separate archival read and pending-delivery restoration and preserve edition-specific provenance.

# Integration

```text
qualified notification intent and owner responses
   ↓
storage module surface
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible storage module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Reload stored notice after test restart: same ID and marked-read status, no new attempt or confirmed delivery from restore.

Original acceptance context: Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
