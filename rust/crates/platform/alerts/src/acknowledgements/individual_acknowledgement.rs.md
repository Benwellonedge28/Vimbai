<!-- Individual Acknowledgement; planned design only, no implementation claimed. -->

# Ownership

This file owns individual acknowledgement for Alerts. The pinned owner design declares `src/acknowledgements/individual_acknowledgement.rs` at line 1161.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Use explicit qualified user's action, not read receipt, app open or passive delivery.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Individual Acknowledgement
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

**Proposed; NotRun.** A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence. Observe this boundary separately: Use explicit qualified user's action, not read receipt, app open or passive delivery.
