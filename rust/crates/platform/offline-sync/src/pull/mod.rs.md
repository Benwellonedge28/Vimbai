# Ownership

This file owns the pull module surface contract for Offline Sync `pull`. The planned target `src/pull/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1039.

Exact repository placement verified against [pinned master](../../OFFLINE-SYNC-DESIGN.md) line 1039 for `rust/crates/platform/offline-sync/src/pull/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. Expose only these mapped local interfaces: `acknowledgement/`, `pagination/`, `pull_context.rs`, `pull_request.rs`, `pull_response.rs`, `pull_result.rs`, `selection/`. Importing the module changes no authority or durable state.

Reconciliation rule: The pull module surface distinguishes context, request, response, pagination, acknowledgements, and named subordinate evidence contracts; importing is inert.

Exact direct planned child contracts: `acknowledgement/mod.rs.md`, `pagination/mod.rs.md`, `pull_context.rs.md`, `pull_request.rs.md`, `pull_response.rs.md`, `pull_result.rs.md`, `selection/mod.rs.md`.

# Integration

```text
authorized session and bounded transfer chunks
   ↓
pull module surface
   ↓
sync staging and receipt reconciliation
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible pull module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture response contains an observed page and missing application reference; the facade exposes the page metadata and reports application outcome unknown, unchanged source inventory.

Case trace: [s04](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s04).

Apply [S04](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
