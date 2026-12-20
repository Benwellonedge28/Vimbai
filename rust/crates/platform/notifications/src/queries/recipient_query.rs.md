<!-- Notifications recipient query; planned design only, no implementation claimed. -->

# Ownership

This file owns the recipient query contract for Notifications `queries`. The planned target `src/queries/recipient_query.rs` appears in the pinned master at source line 2507.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome; no action dispatch, authority change, live mutation or financial effect.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Keep recipient query pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Notifications recipient query
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible recipient query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition. Separately verify this recipient query read model reports unavailable rather than making an unqualified owner result appear complete.
