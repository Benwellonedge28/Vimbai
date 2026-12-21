# Ownership

This file owns revocation reconciliation for sync recovery.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2066](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2066).

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Planned module, not implemented at the pin. OFFLINE-SYNC-DESIGN.md line 2066 specifies src/revocation/revocation_reconciliation.rs.

Required behavior: Mark revoked generations non-writable and keep legitimate committed receipts queryable for authorized reconciliation only.

**File-specific invariant:** Revocation reconciliation compares owner-current scope status with cached historic evidence and preserves exact original identities and confirmed receipts; no restored old authority.

# Integration

```text
scoped replica and verified owner receipt
   ↓
revocation reconciliation for sync recovery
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



### Revision 66: Revocation Reconciliation

**Planned; NotRun.** `src/revocation/revocation_reconciliation.rs` is absent from pin `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) (pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2066).

Mark revoked generations non-writable and keep legitimate committed receipts queryable for authorized reconciliation only.

Acceptance: DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

**File-specific proposed acceptance (NotRun):** Toy replica cache says active D1 and owner D2 revoked. Keep old evidence read-only and current block; pending work no new application.

Original acceptance trace: `DBX12`. This is design qualification only; execution and owner acceptance remain NotRun.
