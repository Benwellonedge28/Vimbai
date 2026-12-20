<!-- Deduplication Key; planned design only, no implementation claimed. -->

# Ownership

This file owns deduplication key for Notifications. The pinned owner design declares `src/deduplication/deduplication_key.rs` at line 1677.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Key by tenant, request purpose, recipient and logical occurrence, not message string.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Deduplication Key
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

**Proposed; NotRun.** One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden. At this module boundary, assert: Key by tenant, request purpose, recipient and logical occurrence, not message string.
