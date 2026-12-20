<!-- Attention / bulk read operation; planned design only, no implementation claimed. -->

# Ownership

This file owns the bulk read operation contract for Notifications `attention`. The planned target `src/attention/bulk_read_operation.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1796.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Carry bulk read operation with the exact qualified attention record. Do not infer another scope, source revision or owner outcome. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Attention / bulk read operation
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible bulk read operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/attention/bulk_read_operation.rs, use an isolated fixture for this contract: Carry bulk read operation with the exact qualified attention record. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
