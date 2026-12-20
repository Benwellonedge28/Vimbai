<!-- Condition Fingerprint; planned design only, no implementation claimed. -->

# Ownership

This file owns condition fingerprint for Alerts. The pinned owner design declares `src/deduplication/condition_fingerprint.rs` at line 941.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Classify semantic continuing condition without discarding distinct source occurrences.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Condition Fingerprint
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

**Proposed; NotRun.** A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation. Observe this boundary separately: Classify semantic continuing condition without discarding distinct source occurrences.
