# Ownership

This file owns the integration / books module surface contract for Offline Sync `integration/books`. The planned target `src/integration/books/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 2202.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `backup_checkpoint_binding.rs`, `book_component_binding.rs`, `book_lifecycle_binding.rs`, `book_reference_binding.rs`, `delta_container_binding.rs`, `portability_validation.rs`, `restoration_generation_binding.rs`, `snapshot_binding.rs`. Importing the module changes no authority or durable state.

Keep snapshot, backup and restoration observations distinct from the Book's current confirmed record edition.

# Integration

```text
approved Book protocol edition and scoped peer declaration
   ↓
integration / books module surface
   ↓
sync session admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration / books module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Book B has snapshot S1 and a proposed restored copy R2 without activation evidence; show S1 as historical and R2 as proposed.

Apply [S01](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
