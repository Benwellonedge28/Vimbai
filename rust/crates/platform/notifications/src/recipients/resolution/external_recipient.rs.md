<!-- External Recipient; planned design only, no implementation claimed. -->

# Ownership

This file owns external recipient for Notifications. The pinned owner design declares `src/recipients/resolution/external_recipient.rs` at line 667.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Route only through explicitly supported verified destination and onboarding context, never synthetic membership.

# Integration

~~~text
authorised invitation or attention producer
   ↓
External Recipient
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

**Proposed; NotRun.** A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed. Observe this boundary separately: Route only through explicitly supported verified destination and onboarding context, never synthetic membership.
