<!-- Alert State; planned design only, no implementation claimed. -->

# Ownership

This file owns alert state for Alerts. The pinned owner design declares `src/lifecycle/alert_state.rs` at line 849.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Represent condition, attention, assignment, resolution and delivery independently; one label cannot make them equivalent.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Alert State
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

**Proposed; NotRun.** A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence. Observe this boundary separately: Represent condition, attention, assignment, resolution and delivery independently; one label cannot make them equivalent.
