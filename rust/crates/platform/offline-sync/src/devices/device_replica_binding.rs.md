# Ownership

This file owns device replica binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:690](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L690).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 690 specifies src/devices/device_replica_binding.rs.

Required behavior: Bind compatible authorized device and replica to exact Book; reconnect cannot widen scope.

**File-specific invariant:** Device-replica binding preserves exact separate device and replica identities/generation and owner scope, not label-based equivalence. Binding shape does not prove valid replica application.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
device replica binding for Offline Sync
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



### Revision 75: Device Replica Binding For Offline Sync

**Planned; NotRun.** `src/devices/device_replica_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 690.

Bind compatible authorized device and replica to exact Book; reconnect cannot widen scope.

Acceptance: IN75-09 (NotRun): Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery.

**File-specific proposed acceptance (NotRun):** An inert replica R1 refers to device D1; current local descriptor D2 lacks qualified relation. Keep proposed binding unconfirmed, no replica effect.

Original acceptance trace: `IN75-09`. This is design qualification only; execution and owner acceptance remain NotRun.
