<!-- Src Inbox interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conflicting_duplicate.rs`, `consumer_idempotency.rs`, `content_identity.rs`, `deduplication_policy.rs`, `deduplication_window.rs`, `delivery_idempotency.rs`, `duplicate_event.rs`, `durable_deduplication.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `inbox_entry.rs`, `inbox_identity.rs`, `inbox_reconciliation.rs`, `inbox_recovery.rs`, `inbox_repository.rs`, `processing_claim.rs`, `processing_completion.rs`, `publication_idempotency.rs`, `receipt_registration.rs`, `transaction_binding.rs`. The pinned owner design declares `src/inbox/mod.rs` at line 1232.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Expose only declared child interfaces: `conflicting_duplicate.rs`, `consumer_idempotency.rs`, `content_identity.rs`, `deduplication_policy.rs`, `deduplication_window.rs`, `delivery_idempotency.rs`, `duplicate_event.rs`, `durable_deduplication.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `inbox_entry.rs`, `inbox_identity.rs`, `inbox_reconciliation.rs`, `inbox_recovery.rs`, `inbox_repository.rs`, `processing_claim.rs`, `processing_completion.rs`, `publication_idempotency.rs`, `receipt_registration.rs`, `transaction_binding.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `conflicting_duplicate.rs`, `consumer_idempotency.rs`, `content_identity.rs`, `deduplication_policy.rs`, `deduplication_window.rs`, `delivery_idempotency.rs`, `duplicate_event.rs`, `durable_deduplication.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `inbox_entry.rs`, `inbox_identity.rs`, `inbox_reconciliation.rs`, `inbox_recovery.rs`, `inbox_repository.rs`, `processing_claim.rs`, `processing_completion.rs`, `publication_idempotency.rs`, `receipt_registration.rs`, `transaction_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified subscription and scoped source stream
   ↓
Src Inbox interface composition
   ↓
consumer processing and durable checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible inbox module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Consumer commits effect for event 7 but loses ACK. Redelivery resolves exact receipt and advances qualified checkpoint once. Event 9 arriving before 8 cannot certify contiguous coverage through 9. For this module, compare closure over `conflicting_duplicate.rs`, `consumer_idempotency.rs`, `content_identity.rs`, `deduplication_policy.rs`, `deduplication_window.rs`, `delivery_idempotency.rs`, `duplicate_event.rs`, `durable_deduplication.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `inbox_entry.rs`, `inbox_identity.rs`, `inbox_reconciliation.rs`, `inbox_recovery.rs`, `inbox_repository.rs`, `processing_claim.rs`, `processing_completion.rs`, `publication_idempotency.rs`, `receipt_registration.rs`, `transaction_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
