<!-- Contact Verification Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns contact verification binding for Notifications. The pinned owner design declares `src/recipients/validation/contact_verification_binding.rs` at line 675.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Use qualified verified contact evidence, not manually typed label or unverified alias, before external send.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Contact Verification Binding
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

**Proposed; NotRun.** A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed. Observe this boundary separately: Use qualified verified contact evidence, not manually typed label or unverified alias, before external send.
