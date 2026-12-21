<!-- Observation Freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns observation freshness for Alerts. The pinned owner design declares `src/observations/quality/observation_freshness.rs` at line 735.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Compare observed time against qualified validity/freshness policy and do not clear with stale input.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Observation Freshness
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

**Proposed; NotRun.** Latest ledger observation is stale or unverified while a monitor suggests clear. Expected: Return unresolved and retain existing alert. Clearing requires eligible owner observation and qualified stability window. Observe this boundary separately: Compare observed time against qualified validity/freshness policy and do not clear with stale input.
