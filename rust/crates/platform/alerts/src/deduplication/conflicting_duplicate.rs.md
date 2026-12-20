<!-- Conflicting Duplicate; planned design only, no implementation claimed. -->

# Ownership

This file owns conflicting duplicate for Alerts. The pinned owner design declares `src/deduplication/conflicting_duplicate.rs` at line 947.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Reject changed scope or input under original key while preserving first observation.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Conflicting Duplicate
   ↓
authorised alert participant or Notifications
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

**Proposed; NotRun.** Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. Observe this boundary separately: Reject changed scope or input under original key while preserving first observation.
