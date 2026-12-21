# Ownership

This file owns the foundation module surface contract for Offline Sync `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 518.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `checkpoint_reference.rs`, `conflict_reference.rs`, `epoch.rs`, `generation.rs`, `invariants.rs`, `operation_reference.rs`, `replica_reference.rs`, `revision.rs`, `sequence.rs`, `session_reference.rs`, `stream_reference.rs`, `transfer_reference.rs`, `validation.rs`, `validity.rs`. Importing the module changes no authority or durable state.

References for checkpoint, operation, revision and generation are distinct typed identifiers even if their display text agrees.

# Integration

```text
approved Book protocol edition and scoped peer declaration
   ↓
foundation module surface
   ↓
sync session admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic operation O1 labelled 7 and checkpoint C1 labelled 7 remain separately identifiable in an administrative status view.

Apply [S01](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
