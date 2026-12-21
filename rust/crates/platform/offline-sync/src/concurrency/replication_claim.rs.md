# Ownership

This file owns replication claim for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1910](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1910).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1910 specifies src/concurrency/replication_claim.rs.

Required behavior: Claims are scoped, revocable and fenced; worker must present authoritative claim generation before advancing progress.

**File-specific invariant:** Replication claim references attempt lease/fence and original operation, not owner application. Competing/stale claims cannot advance checkpoint without same qualified result.

# Integration

```text
scoped replica and verified owner receipt
   ↓
replication claim for sync recovery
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

DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.


---



### Revision 66: Replication Claim

**Planned; NotRun.** `src/concurrency/replication_claim.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1910).

Claims are scoped, revocable and fenced; worker must present authoritative claim generation before advancing progress.

Acceptance: DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.

**File-specific proposed acceptance (NotRun):** Toy A and B claims reference same original key; only B owns current fence marker and one receipt. A delayed report refused, progress unchanged after B.

Original acceptance trace: `DBX14`. This is design qualification only; execution and owner acceptance remain NotRun.
