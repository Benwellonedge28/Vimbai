# Ownership

This file owns checkpoint integrity for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1079](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1079).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 1079 specifies src/checkpoints/checkpoint_integrity.rs.

Required behavior: Compare evidence to ordered accepted range before advancement; valid content digest cannot supply absent stage receipt.


Revision 90: Verify committed position and complete required coverage; byte integrity alone is not application.
**File-specific invariant:** Checkpoint integrity evidence binds original stream/manifest extent and separate receipt coverage; matching byte labels are insufficient for applied or reconciled progress.

# Integration

```text
scoped replica and verified owner receipt
   ↓
checkpoint integrity for sync recovery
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

DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred.

SY90-05 (NotRun) in the [owning master](../../OFFLINE-SYNC-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.


---



### Revision 66: Checkpoint Integrity

**Planned; NotRun.** `src/checkpoints/checkpoint_integrity.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 1079).

Compare evidence to ordered accepted range before advancement; valid content digest cannot supply absent stage receipt.

Acceptance: DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred.

**File-specific proposed acceptance (NotRun):** Toy receive positions 1 and 3 present, position 2 missing and no application receipts. Received contiguous head remains 1, applied unknown/unadvanced and explicit gap.

Original acceptance trace: `DBX13`. This is design qualification only; execution and owner acceptance remain NotRun.
