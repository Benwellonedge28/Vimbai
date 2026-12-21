# Ownership

This file owns the idempotency module surface contract for Notifications `idempotency`. The planned target `src/idempotency/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2236.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `action_idempotency.rs`, `batch_idempotency.rs`, `callback_idempotency.rs`, `conflicting_request.rs`, `delivery_idempotency.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `notification_idempotency.rs`, `read_operation_idempotency.rs`, `recipient_copy_idempotency.rs`, `request_idempotency.rs`. Import does not render, publish, transmit or grant access.

Historical read projections preserve distinct notification, delivery and callback record identity boundaries.

# Integration

```text
qualified notification intent and owner responses
   ↓
idempotency module surface
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic N1, D1 and C1 share a label but have distinct record kinds; none is collapsed into a common receipt.

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
