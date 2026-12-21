<!-- Channel Registry; planned design only, no implementation claimed. -->

# Ownership

This file owns channel registry for Notifications. The pinned owner design declares `src/channels/channel_registry.rs` at line 1069.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

List configured approved channel capabilities separately from previews and simulations; no provider claim from design presence.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Channel Registry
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

**Proposed; NotRun.** A simulation or share preview contains external messaging capability. Expected: No real notification, link redemption, membership or financial effect. Any future live send requires explicit authorized channel and recipient. Observe this boundary separately: List configured approved channel capabilities separately from previews and simulations; no provider claim from design presence.
