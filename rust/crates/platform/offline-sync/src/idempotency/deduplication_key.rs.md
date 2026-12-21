# Ownership

This file owns deduplication key for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1499](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1499).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1499 specifies src/idempotency/deduplication_key.rs.

Required behavior: Key recipient-specific lifecycle effects by scoped exact request, not notification text or provider attempt.

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1499 specifies src/idempotency/deduplication_key.rs.

Required behavior: Key deduplication by tenant, Book, namespace and logical ID; replica coordinates remain separate context rather than retry IDs.

**File-specific invariant:** Deduplication key binds original operation, source scope and payload edition; a transport attempt or reused key under another scope is not same effect.

# Integration

```text
scoped replica and verified owner receipt
   ↓
deduplication key for sync recovery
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

DBX04 (NotRun): Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 66: Deduplication Key

**Planned; NotRun.** `src/idempotency/deduplication_key.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1499).

Key deduplication by tenant, Book, namespace and logical ID; replica coordinates remain separate context rather than retry IDs.

Acceptance: DBX04 (NotRun): Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt.


### Revision 75: Deduplication Key For Offline Sync

**Planned; NotRun.** `src/idempotency/deduplication_key.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1499.

Key recipient-specific lifecycle effects by scoped exact request, not notification text or provider attempt.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Toy requests with same display key under Book A/B remain distinct; within A changed content conflicts. No duplicate reference or new effect.

Original acceptance trace: `DBX04`. This is design qualification only; execution and owner acceptance remain NotRun.
