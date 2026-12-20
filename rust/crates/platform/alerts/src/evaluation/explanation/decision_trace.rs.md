<!-- Decision Trace; planned design only, no implementation claimed. -->

# Ownership

This file owns decision trace for Alerts. The pinned owner design declares `src/evaluation/explanation/decision_trace.rs` at line 795.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Return scoped policy/observation IDs and sanitized reason, not unrelated raw data.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Decision Trace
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

**Proposed; NotRun.** A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content. Observe this boundary separately: Return scoped policy/observation IDs and sanitized reason, not unrelated raw data.
