# Ownership

This file owns the chunking module surface contract for Offline Sync `chunking`. The planned target `src/chunking/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1651.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1651](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1651).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. Expose only these mapped local interfaces: `chunk_descriptor.rs`, `chunk_integrity.rs`, `chunk_manifest.rs`, `chunk_reassembly.rs`, `chunk_selection.rs`, `chunk_validation.rs`, `missing_chunk.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Chunking facade declares exact local descriptor and progress-observation contracts while importing it performs no transfer, integrity verification or storage writes. Direct owner-local child contracts: `chunk_descriptor.rs.md`, `chunk_integrity.rs.md`, `chunk_manifest.rs.md`, `chunk_reassembly.rs.md`, `chunk_selection.rs.md`, `chunk_validation.rs.md`, `missing_chunk.rs.md`.

# Integration

```text
authorized session and bounded transfer chunks
   ↓
chunking module surface
   ↓
sync staging and receipt reconciliation
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible chunking module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture chunk set records original object identity and two segment observations, but third segment evidence absent. Facade reports incomplete observed coverage without loading or writing data.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s04`. This is design qualification only; execution and owner acceptance remain NotRun.
