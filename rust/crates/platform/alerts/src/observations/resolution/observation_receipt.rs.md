<!-- Observation Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns observation receipt for Alerts. The pinned owner design declares `src/observations/resolution/observation_receipt.rs` at line 746.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Bind observation identity, cut, source and durable acceptance. It is not notification delivery or alert acknowledgement.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Observation Receipt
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

**Proposed; NotRun.** Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. Observe this boundary separately: Bind observation identity, cut, source and durable acceptance. It is not notification delivery or alert acknowledgement.
