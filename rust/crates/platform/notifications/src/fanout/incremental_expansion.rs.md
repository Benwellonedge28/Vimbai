# Ownership

This file owns incremental expansion for Notifications.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:710](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L710).

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 710 specifies src/fanout/incremental_expansion.rs.

Required behavior: Resume authorized cursor and exclude independently revoked recipients; avoid duplicate copies from shifted order.

**File-specific invariant:** Fanout expansion record retains original notice reference and qualified disjoint coverage, with missing or revoked independent recipient qualification preventing release.

# Integration

```text
authorised invitation or attention producer
   ↓
incremental expansion for Notifications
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



### Revision 75: Incremental Expansion For Notifications

**Planned; NotRun.** `src/fanout/incremental_expansion.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 710.

Resume authorized cursor and exclude independently revoked recipients; avoid duplicate copies from shifted order.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Synthetic notice N refers to slots S1 and S2, prior report S1 only and S2 current qualification absent. Preserve S1 observation, S2 withheld, no repeat or send.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
