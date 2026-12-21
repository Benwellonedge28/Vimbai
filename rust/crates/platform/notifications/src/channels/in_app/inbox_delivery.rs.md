<!-- Inbox Delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns inbox delivery for Notifications. The pinned owner design declares `src/channels/in_app/inbox_delivery.rs` at line 1077.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Credit durable private inbox receipt only for exact principal and authorized scope, never membership activation.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Inbox Delivery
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

**Proposed; NotRun.** An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. Observe this boundary separately: Credit durable private inbox receipt only for exact principal and authorized scope, never membership activation.
