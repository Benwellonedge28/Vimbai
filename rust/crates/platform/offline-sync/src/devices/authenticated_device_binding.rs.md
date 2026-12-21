# Ownership

This file owns authenticated device binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:689](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L689).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 689 specifies src/devices/authenticated_device_binding.rs.

Required behavior: Use current qualified device/actor evidence under scope; a link URI or forwarded notice never proves device authority.

**File-specific invariant:** Device identity binding references externally qualified scoped device and its generation separately from local label. Former/other device evidence cannot authorize operations.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
authenticated device binding for Offline Sync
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



### Revision 75: Authenticated Device Binding For Offline Sync

**Planned; NotRun.** `src/devices/authenticated_device_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 689.

Use current qualified device/actor evidence under scope; a link URI or forwarded notice never proves device authority.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.

**File-specific proposed acceptance (NotRun):** Two fabricated device references share display name and differ scope/generation. Intended A versus supplied B, generic mismatch and no operation or data.

Original acceptance trace: `IN75-08`. This is design qualification only; execution and owner acceptance remain NotRun.
