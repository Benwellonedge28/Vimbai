<!-- Entry Visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns entry visibility for Notifications. The pinned owner design declares `src/inbox/entries/entry_visibility.rs` at line 743.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Check current viewer identity, Book and scope, including when opened from external notification.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Entry Visibility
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

**Proposed; NotRun.** User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing. At this module boundary, assert: Check current viewer identity, Book and scope, including when opened from external notification.
