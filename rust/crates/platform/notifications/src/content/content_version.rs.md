<!-- Content Version; planned design only, no implementation claimed. -->

# Ownership

This file owns content version for Notifications. The pinned owner design declares `src/content/content_version.rs` at line 893.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Keep immutable rendered version and source revision; edited content gets new version and approval when required.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Content Version
   ↓
authorised recipient or staged delivery service
~~~

# Scalability

No semantic limit is imposed on retained history, recipient, invitation or occurrence counts. Use stable pagination, explicit budgets and typed partial outcomes.

# Determinism

Freeze scope, evidence cut, version and ordering. Replays deduplicate by logical identity without changing qualification.

# Resource safety

Safe Rust only. Bound payload/working memory, accounts and queues. Cancellation preserves durable outcomes and minimum authorized evidence.

# Errors

Distinguish invalid scope, expired, unavailable, conflict and unknown outcome. Never leak private links, advice, credentials or unrelated recipients.

# Serialization

Version evidence and bind originating scope, recipient/occurrence and prior revision. Project only allowed fields; do not serialize key or redemption secrets.

# Testing

**Proposed; NotRun.** An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state. Observe this boundary separately: Keep immutable rendered version and source revision; edited content gets new version and approval when required.
