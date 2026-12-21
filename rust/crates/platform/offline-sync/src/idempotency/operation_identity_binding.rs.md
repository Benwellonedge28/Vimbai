# Ownership

This file owns operation identity binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1498](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1498).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1498 specifies src/idempotency/operation_identity_binding.rs.

Required behavior: Separate logical invitation issue, acceptance and device sync operations; preserve stable original identity on retry.

**File-specific invariant:** Operation identity binding preserves stable original ID, exact scope and intent evidence independently of delivery attempt. Reconnect or retry cannot allocate fresh identity for same uncertain effect.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
operation identity binding for Offline Sync
   ↓
authorised invitation state or replica consumer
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



### Revision 75: Operation Identity Binding For Offline Sync

**Planned; NotRun.** `src/idempotency/operation_identity_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1498.

Separate logical invitation issue, acceptance and device sync operations; preserve stable original identity on retry.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Toy operation O1 has two send-attempt labels and no owner receipt. Both refer to O1; outcome remains Unknown and no new effect identity.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
