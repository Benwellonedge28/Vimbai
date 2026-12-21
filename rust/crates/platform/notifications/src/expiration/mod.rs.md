# Ownership

This file owns the expiration module surface contract for Notifications `expiration`. The planned target `src/expiration/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1433.

Exact repository placement verified against [pinned master](../../NOTIFICATIONS-DESIGN.md) line 1433 for `rust/crates/platform/notifications/src/expiration/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `cancellation_authorisation.rs`, `cancellation_outcome.rs`, `cancellation_policy.rs`, `cancellation_receipt.rs`, `cancellation_request.rs`, `expiration_evidence.rs`, `expiration_policy.rs`, `expiration_reconciliation.rs`, `expiration_time.rs`, `expiration_validation.rs`, `expired_delivery.rs`, `expired_notification.rs`, `pending_delivery_cancellation.rs`, `provider_cancellation_binding.rs`, `scheduled_cancellation.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: expiration_evidence.rs, expiration_policy.rs, expiration_reconciliation.rs, expiration_time.rs, expiration_validation.rs, expired_delivery.rs, expired_notification.rs. Expiration descriptors distinguish policy, expiry observation and evidence without canceling an actual notification. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `expiration_evidence.rs.md`, `expiration_policy.rs.md`, `expiration_reconciliation.rs.md`, `expiration_time.rs.md`, `expiration_validation.rs.md`, `expired_delivery.rs.md`, `expired_notification.rs.md`.

# Integration

```text
qualified notification intent and owner responses
   ↓
expiration module surface
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible expiration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One synthetic template has expiry timestamp but no expiry observation; another reports expired label. Keep declared versus observed fields separate.

Case trace: [n](../../NOTIFICATIONS-ACCEPTANCE-155.md#n).

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
