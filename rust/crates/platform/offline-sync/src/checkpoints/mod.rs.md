# Ownership

This file owns the checkpoints module surface contract for Offline Sync `checkpoints`. The planned target `src/checkpoints/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1074.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1074](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1074).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. Expose only these mapped local interfaces: `checkpoint.rs`, `checkpoint_descriptor.rs`, `checkpoint_generation.rs`, `checkpoint_integrity.rs`, `checkpoint_registry.rs`, `exchange/`, `progress/`, `recovery/`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: checkpoint.rs, checkpoint_descriptor.rs, checkpoint_generation.rs, checkpoint_integrity.rs, checkpoint_registry.rs, exchange/mod.rs, progress/mod.rs, recovery/mod.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `checkpoint.rs.md`, `checkpoint_descriptor.rs.md`, `checkpoint_generation.rs.md`, `checkpoint_integrity.rs.md`, `checkpoint_registry.rs.md`, `exchange/mod.rs.md`, `progress/mod.rs.md`, `recovery/mod.rs.md`.

# Integration

```text
authorized session and bounded transfer chunks
   ↓
checkpoints module surface
   ↓
sync staging and receipt reconciliation
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible checkpoints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S04](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/checkpoints expects all 8 direct children. Omit recovery/mod.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s04`. This is design qualification only; execution and owner acceptance remain NotRun.
