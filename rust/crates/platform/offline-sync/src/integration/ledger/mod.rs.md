# Ownership

This file owns the integration / ledger module surface contract for Offline Sync `integration/ledger`. The planned target `src/integration/ledger/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 2083.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `ledger_checkpoint_binding.rs`, `ledger_commit_evidence_binding.rs`, `ledger_conflict_binding.rs`, `ledger_dependency_binding.rs`, `ledger_operation_reference.rs`, `ledger_reconciliation_binding.rs`, `ledger_validation_binding.rs`. Importing the module changes no authority or durable state.

Report the qualified ledger receipt independently of sync observation and reconciliation candidate state.

# Integration

```text
approved Book protocol edition and scoped peer declaration
   ↓
integration / ledger module surface
   ↓
sync session admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration / ledger module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD20 draft is stored offline and has a sync acknowledgment, but no ledger receipt; report ledger status unconfirmed and retain the draft reference.

Apply [S01](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
