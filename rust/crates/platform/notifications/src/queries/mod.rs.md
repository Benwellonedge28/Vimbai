<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `authorised_projection.rs`, `category_query.rs`, `delivery_query.rs`, `evidence_query.rs`, `failed_delivery_query.rs`, `historical_query.rs`, `inbox_query.rs`, `notification_lookup.rs`, `pagination_binding.rs`, `preference_query.rs`, `priority_query.rs`, `recipient_query.rs`, `scheduled_query.rs`, `search_binding.rs`, `template_query.rs`, `unread_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2503.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Expose only declared child interfaces: `authorised_projection.rs`, `category_query.rs`, `delivery_query.rs`, `evidence_query.rs`, `failed_delivery_query.rs`, `historical_query.rs`, `inbox_query.rs`, `notification_lookup.rs`, `pagination_binding.rs`, `preference_query.rs`, `priority_query.rs`, `recipient_query.rs`, `scheduled_query.rs`, `search_binding.rs`, `template_query.rs`, `unread_query.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `authorised_projection.rs`, `category_query.rs`, `delivery_query.rs`, `evidence_query.rs`, `failed_delivery_query.rs`, `historical_query.rs`, `inbox_query.rs`, `notification_lookup.rs`, `pagination_binding.rs`, `preference_query.rs`, `priority_query.rs`, `recipient_query.rs`, `scheduled_query.rs`, `search_binding.rs`, `template_query.rs`, `unread_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Src Queries module boundary
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition. In a synthetic composition fixture, import each previously qualified child (`authorised_projection.rs`, `category_query.rs`, `delivery_query.rs`, `evidence_query.rs`, `failed_delivery_query.rs`, `historical_query.rs`, `inbox_query.rs`, `notification_lookup.rs`, `pagination_binding.rs`, `preference_query.rs`, `priority_query.rs`, `recipient_query.rs`, `scheduled_query.rs`, `search_binding.rs`, `template_query.rs`, `unread_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
