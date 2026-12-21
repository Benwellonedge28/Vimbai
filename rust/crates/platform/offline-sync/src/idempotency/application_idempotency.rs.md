# Ownership

This file owns application idempotency for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1504](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1504).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1504 specifies src/idempotency/application_idempotency.rs.

Required behavior: Resolve owner activation from exact original operation receipt after communication loss instead of regranting.

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1504 specifies src/idempotency/application_idempotency.rs.

Required behavior: Resolve domain outcome by same immutable logical ID and independent owner receipt after disconnect.

**File-specific invariant:** Owner application recovery must resolve same original operation identity and independently confirmed receipt; unknown result cannot justify a fresh effect identity.

# Integration

```text
scoped replica and verified owner receipt
   ↓
application idempotency for sync recovery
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

DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 66: Application Idempotency

**Planned; NotRun.** `src/idempotency/application_idempotency.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1504).

Resolve domain outcome by same immutable logical ID and independent owner receipt after disconnect.

Acceptance: DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting.


### Revision 75: Application Idempotency For Offline Sync

**Planned; NotRun.** `src/idempotency/application_idempotency.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1504.

Resolve owner activation from exact original operation receipt after communication loss instead of regranting.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Toy operation O1 loses reply after independent receipt R1 recorded; repeated original lookup returns R1 if present. Missing result remains Unknown rather than new operation.

Original acceptance trace: `DBX01`. This is design qualification only; execution and owner acceptance remain NotRun.
