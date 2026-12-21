<!-- Alert Creation; planned design only, no implementation claimed. -->

# Ownership

This file owns alert creation for Alerts. The pinned owner design declares `src/generation/commitment/alert_creation.rs` at line 831.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Persist Alert identity, occurrence and rule effect in qualified shared transaction or recoverable state; no partial success.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Alert Creation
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

**Proposed; NotRun.** Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. Observe this boundary separately: Persist Alert identity, occurrence and rule effect in qualified shared transaction or recoverable state; no partial success.
