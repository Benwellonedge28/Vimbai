# Ownership

This file owns recipient partition for Notifications.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:709](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L709).

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 709 specifies src/fanout/recipient_partition.rs.

Required behavior: Process deterministically paged recipients with disjoint coverage and bounded work.

**File-specific invariant:** Recipient partition descriptors preserve original notice, stable scope and disjoint coverage. Missing qualified scope or incomplete partition report prevents claiming complete expansion.

# Integration

```text
authorised invitation or attention producer
   ↓
recipient partition for Notifications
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

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 75: Recipient Partition For Notifications

**Planned; NotRun.** `src/fanout/recipient_partition.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 709.

Process deterministically paged recipients with disjoint coverage and bounded work.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Mock partition P1 covers slots A/B, P2 descriptor lacks qualifying result for C. View coverage partial and C withheld, no recipients contacted.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
