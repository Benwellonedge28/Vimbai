<!-- Device Endpoint Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns device endpoint binding for Notifications. The pinned owner design declares `src/channels/push/device_endpoint_binding.rs` at line 1105.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Validate current device/recipient and notification preference; stale endpoint doesn't grant scope.

# Integration

~~~text
authorised invitation or attention producer
   ↓
Device Endpoint Binding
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

**Proposed; NotRun.** Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery. Observe this boundary separately: Validate current device/recipient and notification preference; stale endpoint doesn't grant scope.
