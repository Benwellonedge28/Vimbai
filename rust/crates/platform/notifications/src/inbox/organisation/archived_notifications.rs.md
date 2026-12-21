<!-- Archived Notifications; planned design only, no implementation claimed. -->

# Ownership

This file owns the archived notifications contract for Notifications `inbox/organisation`. The pinned owner design declares `src/inbox/organisation/archived_notifications.rs` at line 754.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Carry archived notifications with the exact qualified inbox / organisation record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Archived Notifications
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible archived notifications work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition. In the archived notifications projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
