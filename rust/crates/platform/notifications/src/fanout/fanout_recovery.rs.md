# Ownership

This file owns fanout recovery for Notifications.

Exact repository placement verified against pinned master line 716; planned design only, not implementation evidence.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 716 specifies src/fanout/fanout_recovery.rs.

Required behavior: Resolve same request and recipient copy identity after crash; do not replay already written copies.

Reconciliation rule: Recovery report retains original batch identity and unresolved observation set.

# Integration

```text
authorised invitation or attention producer
   ↓
fanout recovery for Notifications
   ↓
authorised recipient or staged delivery service
```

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

File-specific proposed acceptance (NotRun): A restarted report shows one confirmed copy and two unknown; record one confirmed, two unresolved.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 75: Fanout Recovery For Notifications

**Planned; NotRun.** `src/fanout/fanout_recovery.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 716.

Resolve same request and recipient copy identity after crash; do not replay already written copies.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.
