<!-- Src Inbox Operations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `archive.rs`, `bulk_operations.rs`, `delete.rs`, `dismiss.rs`, `mark_all_read.rs`, `mark_read.rs`, `mark_unread.rs`, `restore.rs`. The pinned owner design declares `src/inbox/operations/mod.rs` at line 758.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Expose only declared child interfaces: `archive.rs`, `bulk_operations.rs`, `delete.rs`, `dismiss.rs`, `mark_all_read.rs`, `mark_read.rs`, `mark_unread.rs`, `restore.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `archive.rs`, `bulk_operations.rs`, `delete.rs`, `dismiss.rs`, `mark_all_read.rs`, `mark_read.rs`, `mark_unread.rs`, `restore.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Src Inbox Operations interface composition
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible inbox / operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition. For this module, compare closure over `archive.rs`, `bulk_operations.rs`, `delete.rs`, `dismiss.rs`, `mark_all_read.rs`, `mark_read.rs`, `mark_unread.rs`, `restore.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
