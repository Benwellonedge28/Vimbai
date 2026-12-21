# Ownership

This file owns the recovery / replica recovery module surface contract for Offline Sync `recovery/replica_recovery`. The planned target `src/recovery/replica_recovery/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 2296.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2296](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2296).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `checkpoint_recovery.rs`, `damaged_replica.rs`, `generation_recovery.rs`, `restored_replica.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Replica recovery facade exposes local damage, recovery proposal and independent outcome report interfaces. Missing qualification keeps staged recovery incomplete, and importing changes no replica. Direct owner-local child contracts: `checkpoint_recovery.rs.md`, `damaged_replica.rs.md`, `generation_recovery.rs.md`, `restored_replica.rs.md`.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
recovery / replica recovery module surface
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible recovery / replica recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S06](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy replica damage report has preserved unsent draft and no matching recovery result. Facade retains draft and recovery unresolved.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s06`. This is design qualification only; execution and owner acceptance remain NotRun.
