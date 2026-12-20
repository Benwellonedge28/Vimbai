<!-- Trigger Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns trigger receipt for Alerts. The pinned owner design declares `src/generation/triggering/trigger_receipt.rs` at line 827.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Record domain trigger outcome independently of who was notified or what they read.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Trigger Receipt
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

**Proposed; NotRun.** Provider accepts a message but delivery or recipient receipt is unavailable. Expected: Report accepted-by-provider only, not delivered, read, acknowledged or accepted invitation. Observe this boundary separately: Record domain trigger outcome independently of who was notified or what they read.
