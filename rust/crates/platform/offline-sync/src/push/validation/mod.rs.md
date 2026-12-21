# Ownership

This file owns the push / validation module surface contract for Offline Sync `push/validation`. The planned target `src/push/validation/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1015.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1015](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1015).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. Expose only these mapped local interfaces: `batch_validation.rs`, `duplicate_validation.rs`, `replica_validation.rs`, `scope_validation.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: batch_validation.rs, duplicate_validation.rs, replica_validation.rs, scope_validation.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `batch_validation.rs.md`, `duplicate_validation.rs.md`, `replica_validation.rs.md`, `scope_validation.rs.md`.

# Integration

```text
authorized session and bounded transfer chunks
   ↓
push / validation module surface
   ↓
sync staging and receipt reconciliation
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible push / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S04](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/push/validation expects all 4 direct children. Omit scope_validation.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s04`. This is design qualification only; execution and owner acceptance remain NotRun.
