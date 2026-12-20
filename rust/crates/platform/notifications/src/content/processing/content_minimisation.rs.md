<!-- Content Minimisation; planned design only, no implementation claimed. -->

# Ownership

This file owns content minimisation for Notifications. The pinned owner design declares `src/content/processing/content_minimisation.rs` at line 910.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Use minimal user-appropriate alert labels and opaque lookup references instead of protected payload or long-lived links.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Content Minimisation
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

**Proposed; NotRun.** A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content. Observe this boundary separately: Use minimal user-appropriate alert labels and opaque lookup references instead of protected payload or long-lived links.
