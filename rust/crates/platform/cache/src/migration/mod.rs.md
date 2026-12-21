<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `counter_reconciliation.rs`, `duplicate_key_reconciliation.rs`, `generation_assignment.rs`, `legacy_cache_counter.rs`, `legacy_cache_entry.rs`, `legacy_capacity.rs`, `legacy_expiration.rs`, `legacy_key.rs`, `legacy_scope.rs`, `legacy_timestamp.rs`, `legacy_value.rs`, `migration_receipt.rs`, `migration_validation.rs`, `namespace_assignment.rs`, `obsolete_entry_discard.rs`, `unverified_source_revision.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2885.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. Expose the mapped local interfaces: `counter_reconciliation.rs`, `duplicate_key_reconciliation.rs`, `generation_assignment.rs`, `legacy_cache_counter.rs`, `legacy_cache_entry.rs`, `legacy_capacity.rs`, `legacy_expiration.rs`, `legacy_key.rs`, `legacy_scope.rs`, `legacy_timestamp.rs`, `legacy_value.rs`, `migration_receipt.rs`, `migration_validation.rs`, `namespace_assignment.rs`, `obsolete_entry_discard.rs`, `unverified_source_revision.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `counter_reconciliation.rs`, `duplicate_key_reconciliation.rs`, `generation_assignment.rs`, `legacy_cache_counter.rs`, `legacy_cache_entry.rs`, `legacy_capacity.rs`, `legacy_expiration.rs`, `legacy_key.rs`, `legacy_scope.rs`, `legacy_timestamp.rs`, `legacy_value.rs`, `migration_receipt.rs`, `migration_validation.rs`, `namespace_assignment.rs`, `obsolete_entry_discard.rs`, `unverified_source_revision.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Src Migration module boundary
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write. In a synthetic composition fixture, import each previously qualified child (`counter_reconciliation.rs`, `duplicate_key_reconciliation.rs`, `generation_assignment.rs`, `legacy_cache_counter.rs`, `legacy_cache_entry.rs`, `legacy_capacity.rs`, `legacy_expiration.rs`, `legacy_key.rs`, `legacy_scope.rs`, `legacy_timestamp.rs`, `legacy_value.rs`, `migration_receipt.rs`, `migration_validation.rs`, `namespace_assignment.rs`, `obsolete_entry_discard.rs`, `unverified_source_revision.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
