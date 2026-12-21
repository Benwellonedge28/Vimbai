# Ownership

This file owns fanout request for Notifications.

Exact repository placement verified against pinned master line 705; planned design only, not implementation evidence.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 705 specifies src/fanout/fanout_request.rs.

Required behavior: Freeze request, intended population, consent basis and immutable source revision.

Reconciliation rule: A fanout request retains source revision and intended set as proposal, not dissemination.

# Integration

```text
authorised invitation or attention producer
   ↓
fanout request for Notifications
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

File-specific proposed acceptance (NotRun): Synthetic request names three recipient labels and no receipts; three planned only.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 75: Fanout Request For Notifications

**Planned; NotRun.** `src/fanout/fanout_request.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 705.

Freeze request, intended population, consent basis and immutable source revision.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.
