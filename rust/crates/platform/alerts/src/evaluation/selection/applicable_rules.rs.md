<!-- Applicable Rules; planned design only, no implementation claimed. -->

# Ownership

This file owns applicable rules for Alerts. The pinned owner design declares `src/evaluation/selection/applicable_rules.rs` at line 767.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Select permitted matching namespace, Book, time and category before evaluation to avoid spilling into unrelated rules.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Applicable Rules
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

**Proposed; NotRun.** Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. Observe this boundary separately: Select permitted matching namespace, Book, time and category before evaluation to avoid spilling into unrelated rules.
