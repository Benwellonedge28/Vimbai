# Ownership

This file owns authenticated actor binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2027](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2027).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 2027 specifies src/authority_binding/authenticated_actor_binding.rs.

Required behavior: Check intended authenticated person and current purpose, never assume link-holder is recipient.

**File-specific invariant:** Bind externally verified actor reference and exact intended purpose/scope separately from transport/session labels; missing actor correspondence refuses protected access and hides source details.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
authenticated actor binding for Offline Sync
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

IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 75: Authenticated Actor Binding For Offline Sync

**Planned; NotRun.** `src/authority_binding/authenticated_actor_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2027.

Check intended authenticated person and current purpose, never assume link-holder is recipient.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.

**File-specific proposed acceptance (NotRun):** Two inert sync descriptors share actor display label but different verified-reference IDs; intended actor A vs presented B. Expected mismatch/withheld and no operation or data.

Original acceptance trace: `IN75-08`. This is design qualification only; execution and owner acceptance remain NotRun.
