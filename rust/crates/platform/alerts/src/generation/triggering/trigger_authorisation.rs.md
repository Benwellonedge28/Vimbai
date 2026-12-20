<!-- Trigger Authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns trigger authorisation for Alerts. The pinned owner design declares `src/generation/triggering/trigger_authorisation.rs` at line 825.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Require current role/capability where needed, without inferring authority from assigned owner name.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Trigger Authorisation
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

**Proposed; NotRun.** Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access. Observe this boundary separately: Require current role/capability where needed, without inferring authority from assigned owner name.
