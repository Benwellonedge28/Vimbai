<!-- Inbox / historical query; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical query contract for Notifications `inbox/queries`. The planned target `src/inbox/queries/historical_query.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 774.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Qualify authorized historical query at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Inbox / historical query
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible historical query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/inbox/queries/historical_query.rs, use an isolated fixture for this contract: Qualify authorized historical query at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
