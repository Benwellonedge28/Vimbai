<!-- Expiration; planned design only, no implementation claimed. -->

# Ownership

This file owns expiration for Alerts. The pinned owner design declares `src/lifecycle/expiration.rs` at line 861.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Apply temporal rules to no-new-dispatch while preserving prior event and externally visible history.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Expiration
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

**Proposed; NotRun.** An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history. Observe this boundary separately: Apply temporal rules to no-new-dispatch while preserving prior event and externally visible history.
