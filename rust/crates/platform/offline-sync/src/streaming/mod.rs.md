# Ownership

This file owns the streaming module surface contract for Offline Sync `streaming`. The planned target `src/streaming/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1632.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. Expose only these mapped local interfaces: `stream_completion.rs`, `stream_descriptor.rs`, `stream_position.rs`, `stream_progress.rs`, `stream_reader_contract.rs`, `stream_resume.rs`, `stream_validation.rs`, `stream_writer_contract.rs`. Importing the module changes no authority or durable state.

Separate expected record count, observed position and qualified completion in the displayed status.

# Integration

```text
authorized session and bounded transfer chunks
   ↓
streaming module surface
   ↓
sync staging and receipt reconciliation
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible streaming module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An import stream descriptor expects five entries but status shows four and no completion record; display four observed and incomplete.

Apply [S04](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
