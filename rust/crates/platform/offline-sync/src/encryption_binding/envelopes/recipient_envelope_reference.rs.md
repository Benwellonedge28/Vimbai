# Ownership

This file owns the recipient envelope reference contract for Offline Sync `encryption_binding/envelopes`. The planned target `src/encryption_binding/envelopes/recipient_envelope_reference.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1986.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1986](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1986).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For recipient envelope reference, bind the encryption binding / envelopes record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

**File-specific invariant:** Recipient envelope reference is opaque and bound to recipient identity/scope and original generation; display identity is never key possession or permission.

# Integration

```text
current Tenancy and Access Control decisions and device evidence
   ↓
recipient envelope reference
   ↓
replication admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible recipient envelope reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S02](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two inert recipient descriptors share display label but different references; envelope names A while request B. Refuse/withhold without material or recipient data.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s02`. This is design qualification only; execution and owner acceptance remain NotRun.
