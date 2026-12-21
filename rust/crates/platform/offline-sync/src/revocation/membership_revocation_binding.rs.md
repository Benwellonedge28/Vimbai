# Ownership

This file owns membership revocation binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2061](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2061).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 2061 specifies src/revocation/membership_revocation_binding.rs.

Required behavior: Recheck current revoke outcome before delivering keys or continuing sync; do not erase prior receipt.

**File-specific invariant:** Membership revocation consumes current owner lifecycle reference distinct from cached membership row. Former active record remains historical, not new permission.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
membership revocation binding for Offline Sync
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

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 75: Membership Revocation Binding For Offline Sync

**Planned; NotRun.** `src/revocation/membership_revocation_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2061.

Recheck current revoke outcome before delivering keys or continuing sync; do not erase prior receipt.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** Toy member cached active M1 and external current revoked M2. Keep M1 historical, draft pending and no protected apply.

Original acceptance trace: `IN75-07`. This is design qualification only; execution and owner acceptance remain NotRun.
