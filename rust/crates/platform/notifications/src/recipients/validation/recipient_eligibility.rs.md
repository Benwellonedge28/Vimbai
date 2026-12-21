<!-- Recipient Eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient eligibility for Notifications. The pinned owner design declares `src/recipients/validation/recipient_eligibility.rs` at line 676.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Check latest invite, scope, preferences and expiry where applicable before scheduled dispatch.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Recipient Eligibility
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

**Proposed; NotRun.** An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history. Observe this boundary separately: Check latest invite, scope, preferences and expiry where applicable before scheduled dispatch.
