<!-- Evaluation Checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluation checkpoint for Alerts. The pinned owner design declares `src/evaluation/state/evaluation_checkpoint.rs` at line 785.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Retain exact source event frontier and policy cut, verifying restored links before activation.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Evaluation Checkpoint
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

**Proposed; NotRun.** An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state. Observe this boundary separately: Retain exact source event frontier and policy cut, verifying restored links before activation.
