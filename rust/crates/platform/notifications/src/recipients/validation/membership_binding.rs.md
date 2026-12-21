<!-- Membership Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns membership binding for Notifications. The pinned owner design declares `src/recipients/validation/membership_binding.rs` at line 673.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Use owner-authorized membership evidence for applicable channel; an invitation target is not yet an active member.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Membership Binding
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

**Proposed; NotRun.** An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. Observe this boundary separately: Use owner-authorized membership evidence for applicable channel; an invitation target is not yet an active member.
