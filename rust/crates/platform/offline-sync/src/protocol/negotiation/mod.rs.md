# Ownership

This file owns the protocol / negotiation module surface contract for Offline Sync `protocol/negotiation`. The planned target `src/protocol/negotiation/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 594.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 594 for `rust/crates/platform/offline-sync/src/protocol/negotiation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `capability_negotiation.rs`, `compatibility_validation.rs`, `negotiation_result.rs`, `profile_negotiation.rs`, `version_negotiation.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Expose the five declared local negotiation descriptors without conferring authority or opening a connection by importing the module; a recorded agreement refers to explicit profile/version.

Exact direct planned child contracts: `capability_negotiation.rs.md`, `compatibility_validation.rs.md`, `negotiation_result.rs.md`, `profile_negotiation.rs.md`, `version_negotiation.rs.md`.

# Integration

```text
approved Book protocol edition and scoped peer declaration
   ↓
protocol / negotiation module surface
   ↓
sync session admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible protocol / negotiation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two mock negotiation outcomes reference version V1 and V2 respectively; the facade presents both descriptor references and an unknown compatibility status, with no transport opening or owner effect.

Case trace: [s01](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01).

Apply [S01](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
