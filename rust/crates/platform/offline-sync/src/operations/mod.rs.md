# Ownership

This file owns the operations module surface contract for Offline Sync `operations`. The planned target `src/operations/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 806.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:806](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L806).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Separate local save, transport acceptance, durable sync storage, owner application and posting. Resolve unknown effects by original scoped ID; same identity with changed payload is conflict, not retry. Expose only these mapped local interfaces: `application/`, `classification/`, `operation.rs`, `operation_descriptor.rs`, `operation_envelope.rs`, `operation_identity.rs`, `operation_kind.rs`, `operation_provenance.rs`, `operation_status.rs`, `validation/`. Importing the module changes no authority or durable state.

**File-specific invariant:** Operations facade declares exact local descriptor and nested classification, application and validation interface families; importing it applies no operation and cannot infer owner posting. Direct owner-local child contracts: `application/mod.rs.md`, `classification/mod.rs.md`, `operation.rs.md`, `operation_descriptor.rs.md`, `operation_envelope.rs.md`, `operation_identity.rs.md`, `operation_kind.rs.md`, `operation_provenance.rs.md`, `operation_status.rs.md`, `validation/mod.rs.md`.

# Integration

```text
source operation and versioned change references
   ↓
operations module surface
   ↓
authorized delivery and qualified effect lookup
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PayloadConflict`, `OutcomeUnknown`, `SequenceGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `change_digest_ref`, `stream_sequence`, `causal_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S03](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock operation descriptor O carries a capture reference and no owner result. The facade exposes identity, kind and evidence separately without recording delivery or application.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s03`. This is design qualification only; execution and owner acceptance remain NotRun.
