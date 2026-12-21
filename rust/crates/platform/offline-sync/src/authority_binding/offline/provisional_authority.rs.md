# Ownership

This file owns provisional authority for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2039](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2039).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 2039 specifies src/authority_binding/offline/provisional_authority.rs.

Required behavior: Allow offline drafting or showing cached status where authorized, not activating new remote membership without authority.

**File-specific invariant:** Provisional authority evidence labels offline intent only; no current owner decision/result means work remains draft, never posted.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
provisional authority for Offline Sync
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

IN75-09 (NotRun): Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery.


---



### Revision 75: Provisional Authority For Offline Sync

**Planned; NotRun.** `src/authority_binding/offline/provisional_authority.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2039.

Allow offline drafting or showing cached status where authorized, not activating new remote membership without authority.

Acceptance: IN75-09 (NotRun): Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery.

**File-specific proposed acceptance (NotRun):** An inert queued descriptor has offline lease reference and no current owner outcome. Keep provisional and no confirmed application; no real lease or network action.

Original acceptance trace: `IN75-09`. This is design qualification only; execution and owner acceptance remain NotRun.
