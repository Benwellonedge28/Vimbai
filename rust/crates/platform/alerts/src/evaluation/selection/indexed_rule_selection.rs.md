<!-- Indexed Rule Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns indexed rule selection for Alerts. The pinned owner design declares `src/evaluation/selection/indexed_rule_selection.rs` at line 769.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Return authoritative stable-scope candidate set from indexed evidence; unavailable index doesn't prove absence of qualifying rules.

# Integration

~~~text
qualified event, observation or authorised monitoring rule
   ↓
Indexed Rule Selection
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

**Proposed; NotRun.** Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. Observe this boundary separately: Return authoritative stable-scope candidate set from indexed evidence; unavailable index doesn't prove absence of qualifying rules.
