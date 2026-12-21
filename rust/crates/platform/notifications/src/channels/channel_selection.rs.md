<!-- Channel Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns channel selection for Notifications. The pinned owner design declares `src/channels/channel_selection.rs` at line 1072.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Choose eligible authorised channel based on purpose, disclosure, preferences and verified destination, not convenience.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Channel Selection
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

**Proposed; NotRun.** Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates. Observe this boundary separately: Choose eligible authorised channel based on purpose, disclosure, preferences and verified destination, not convenience.
