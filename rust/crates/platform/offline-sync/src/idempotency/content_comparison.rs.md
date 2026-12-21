# Ownership

This file owns content comparison for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1502](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1502).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 1502 specifies src/idempotency/content_comparison.rs.

Required behavior: Bind signed purpose, recipient, Book, role and revision to exact digest; refuse changed same-key payloads.

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1502 specifies src/idempotency/content_comparison.rs.

Required behavior: Compare canonical version and digest; restore must not make different payload under same ID compare equal.

**File-specific invariant:** Idempotency equivalence requires exact original scoped identity and canonical content-reference match; equal display value or digest label alone cannot merge conflicting operations.

# Integration

```text
scoped replica and verified owner receipt
   ↓
content comparison for sync recovery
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

IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.


---



### Revision 66: Content Comparison

**Planned; NotRun.** `src/idempotency/content_comparison.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1502).

Compare canonical version and digest; restore must not make different payload under same ID compare equal.

Acceptance: DBX04 (NotRun): Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt.


### Revision 75: Content Comparison For Offline Sync

**Planned; NotRun.** `src/idempotency/content_comparison.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1502.

Bind signed purpose, recipient, Book, role and revision to exact digest; refuse changed same-key payloads.

Acceptance: IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.

**File-specific proposed acceptance (NotRun):** Two inert requests share original key but different target scope/content references. Expected conflict and no second owner outcome; preserve prior receipt if present.

Original acceptance trace: `DBX04`. This is design qualification only; execution and owner acceptance remain NotRun.
