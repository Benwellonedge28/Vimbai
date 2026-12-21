<!-- Trigger Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns trigger validation for Alerts. The pinned owner design declares `src/generation/triggering/trigger_validation.rs` at line 824.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Check approved rule state, compatible qualified observation, scope and operation uniqueness.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Trigger Validation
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

**Proposed; NotRun.** Latest ledger observation is stale or unverified while a monitor suggests clear. Expected: Return unresolved and retain existing alert. Clearing requires eligible owner observation and qualified stability window. Observe this boundary separately: Check approved rule state, compatible qualified observation, scope and operation uniqueness.
