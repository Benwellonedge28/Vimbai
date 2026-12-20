<!-- Migration / metadata revision migration; planned design only, no implementation claimed. -->

# Ownership

This file owns the metadata revision migration contract for Offline Sync `migration/replication`. The planned target `src/migration/replication/metadata_revision_migration.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 2504.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For metadata revision migration, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Migration / metadata revision migration
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible metadata revision migration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/replication/metadata_revision_migration.rs, use an isolated fixture for this contract: For metadata revision migration, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
