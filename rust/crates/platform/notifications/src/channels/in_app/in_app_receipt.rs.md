<!-- In App Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns in app receipt for Notifications. The pinned owner design declares `src/channels/in_app/in_app_receipt.rs` at line 1080.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Return committed inbox presence under qualified storage, not recipient reading or acceptance.

# Integration

~~~text
authorised invitation or attention producer
   ↓
In App Receipt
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

**Proposed; NotRun.** Provider accepts a message but delivery or recipient receipt is unavailable. Expected: Report accepted-by-provider only, not delivered, read, acknowledged or accepted invitation.
