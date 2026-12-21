<!-- Acknowledgement Authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns acknowledgement authorisation for Alerts. The pinned owner design declares `src/acknowledgements/acknowledgement_authorisation.rs` at line 1160.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Verify current role scope and state at atomic acknowledgment and escalation boundary.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Acknowledgement Authorisation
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

**Proposed; NotRun.** Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access. Observe this boundary separately: Verify current role scope and state at atomic acknowledgment and escalation boundary.
