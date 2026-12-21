<!-- Role Recipient; planned design only, no implementation claimed. -->

# Ownership

This file owns role recipient for Notifications. The pinned owner design declares `src/recipients/resolution/role_recipient.rs` at line 663.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Resolve current assigned role through authoritative Tenancy/Access Control; role title does not confer receipt rights.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Role Recipient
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

**Proposed; NotRun.** Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access. Observe this boundary separately: Resolve current assigned role through authoritative Tenancy/Access Control; role title does not confer receipt rights.
