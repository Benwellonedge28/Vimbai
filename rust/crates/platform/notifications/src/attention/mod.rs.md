# Ownership

This file owns the attention module surface contract for Notifications `attention`. The planned target `src/attention/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1788.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Expose only declared child interfaces: `attention_reconciliation.rs`, `attention_state.rs`, `attention_verification.rs`, `bulk_read_operation.rs`, `opened_state.rs`, `read_history.rs`, `read_receipt.rs`, `read_snapshot.rs`, `read_state.rs`, `seen_state.rs`, `unread_state.rs`. Import does not render, publish, transmit or grant access.

Recipient attention combines personal unread records and occurrence labels without marking another inbox read.

# Integration

```text
scoped per-recipient records and current authorization
   ↓
attention module surface
   ↓
private inbox views and audit evidence
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible attention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Make copies A and B of same notice, read A and check B retains unread count and same delivery evidence.

Original acceptance context: Apply [M](../../NOTIFICATIONS-ACCEPTANCE-156.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
