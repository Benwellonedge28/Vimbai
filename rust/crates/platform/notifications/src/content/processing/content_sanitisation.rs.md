<!-- Content Sanitisation; planned design only, no implementation claimed. -->

# Ownership

This file owns content sanitisation for Notifications. The pinned owner design declares `src/content/processing/content_sanitisation.rs` at line 908.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Render only safe supported templates; prevent private material from entering unintended channel previews.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Content Sanitisation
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

**Proposed; NotRun.** A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content. Observe this boundary separately: Render only safe supported templates; prevent private material from entering unintended channel previews.
