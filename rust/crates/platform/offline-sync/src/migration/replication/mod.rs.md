# Ownership

This file owns the migration / replication module surface contract for Offline Sync `migration/replication`. The planned target `src/migration/replication/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at pinned source line 2500.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `checkpoint_migration.rs`, `metadata_revision_migration.rs`, `operation_identity_migration.rs`, `replica_generation_migration.rs`, `sequence_migration.rs`. Importing the module changes no authority or durable state.

Migrated transport checkpoints cannot become write qualifications; retain the original sequence scope and mark unverified references explicitly.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
migration / replication module surface
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / replication module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import a legacy cursor at index 8 with no target writer qualification. Read only in staging, report checkpoint provenance, and generate no new apply.

Original acceptance context: Apply [S06](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
