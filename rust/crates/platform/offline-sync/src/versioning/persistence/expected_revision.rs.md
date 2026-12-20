<!-- Versioning / expected revision; planned design only, no implementation claimed. -->

# Ownership

This file owns the expected revision contract for Offline Sync `versioning/persistence`. The planned target `src/versioning/persistence/expected_revision.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1238.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For expected revision, bind the versioning / persistence record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Versioning / expected revision
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible expected revision work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/versioning/persistence/expected_revision.rs, use an isolated fixture for this contract: For expected revision, bind the versioning / persistence record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
