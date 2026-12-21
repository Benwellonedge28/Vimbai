# Ownership

This file owns authority epoch change for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2063](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2063).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 2063 specifies src/revocation/authority_epoch_change.rs.

Required behavior: Do not restore an outdated policy epoch from a valid snapshot; compare current authority before activation.

**File-specific invariant:** Authority epoch change preserves previous historical evidence and current externally recorded disposition; stale epoch cannot authorize new apply.

# Integration

```text
scoped replica and verified owner receipt
   ↓
authority epoch change for sync recovery
   ↓
authorised Book replica or owner reconciliation
```

# Scalability

No semantic limit is imposed on history length, generation count or eligible operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, schema, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, relevant cut or generation, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.


---



### Revision 66: Authority Epoch Change

**Planned; NotRun.** `src/revocation/authority_epoch_change.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2063).

Do not restore an outdated policy epoch from a valid snapshot; compare current authority before activation.

Acceptance: DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

**File-specific proposed acceptance (NotRun):** Toy epoch E1 approved historic, E2 reports revoked. Keep E1 history and pending work cannot qualify under E1; no commit.

Original acceptance trace: `DBX12`. This is design qualification only; execution and owner acceptance remain NotRun.
