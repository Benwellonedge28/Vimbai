<!-- Migration / legacy record version; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy record version contract for Offline Sync `migration`. The planned target `src/migration/legacy_record_version.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 2490.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For legacy record version, bind the migration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Migration / legacy record version
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible legacy record version work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/legacy_record_version.rs, use an isolated fixture for this contract: For legacy record version, bind the migration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
