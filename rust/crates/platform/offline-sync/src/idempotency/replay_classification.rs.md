# Ownership

This file owns replay classification for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1503](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1503).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1503 specifies src/idempotency/replay_classification.rs.

Required behavior: Use qualified stage, current expiry and scope before handling replay. Historic delivery remains evidence only.

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1503 specifies src/idempotency/replay_classification.rs.

Required behavior: Distinguish identical, conflict, obsolete generation, expired horizon and unresolved outcome; no unsafe automatic reapply.

**File-specific invariant:** Replay classification distinguishes original matching, conflicting, expired/unknown and separately confirmed results; expired transport claim does not prove no owner effect.

# Integration

```text
scoped replica and verified owner receipt
   ↓
replay classification for sync recovery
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

DBX05 (NotRun): Compaction is requested while a retained incremental backup and admissible replica depend on an old tombstone. Expected: Dependency blocks removal; once legitimately expired, a stale replica requires rebootstrap rather than resurrecting data.

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 66: Replay Classification

**Planned; NotRun.** `src/idempotency/replay_classification.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1503).

Distinguish identical, conflict, obsolete generation, expired horizon and unresolved outcome; no unsafe automatic reapply.

Acceptance: DBX05 (NotRun): Compaction is requested while a retained incremental backup and admissible replica depend on an old tombstone. Expected: Dependency blocks removal; once legitimately expired, a stale replica requires rebootstrap rather than resurrecting data.


### Revision 75: Replay Classification For Offline Sync

**Planned; NotRun.** `src/idempotency/replay_classification.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1503.

Use qualified stage, current expiry and scope before handling replay. Historic delivery remains evidence only.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** An inert report marks original O1 with claim expiry and missing final receipt. Classify Unknown, not new request or accepted replay, no reapplication.

Original acceptance trace: `DBX05`. This is design qualification only; execution and owner acceptance remain NotRun.
