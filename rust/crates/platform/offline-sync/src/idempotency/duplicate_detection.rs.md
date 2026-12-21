# Ownership

This file owns duplicate detection for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1501](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1501).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1501 specifies src/idempotency/duplicate_detection.rs.

Required behavior: Identical invitation replay returns original pending or active outcome with no second membership.

**File-specific invariant:** Duplicate detection distinguishes exact replay of same scoped operation from conflicting content/recipient; repeats cannot produce duplicate owner effect.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
duplicate detection for Offline Sync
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



### Revision 75: Duplicate Detection For Offline Sync

**Planned; NotRun.** `src/idempotency/duplicate_detection.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1501.

Identical invitation replay returns original pending or active outcome with no second membership.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Two synthetic invitation-related operations reuse exact original ID and one has changed recipient reference. Matching repeat preserves existing outcome, conflicting repeat refused, no second owner effect.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
