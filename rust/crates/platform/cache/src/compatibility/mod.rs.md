<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_capacity_mapping.rs`, `legacy_clear_contract.rs`, `legacy_json_value.rs`, `legacy_read_contract.rs`, `legacy_remove_contract.rs`, `legacy_route_binding.rs`, `legacy_statistics_contract.rs`, `legacy_ttl_mapping.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2916.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. Expose the mapped local interfaces: `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_cache_exports.rs`, `legacy_capacity_mapping.rs`, `legacy_clear_contract.rs`, `legacy_json_value.rs`, `legacy_read_contract.rs`, `legacy_remove_contract.rs`, `legacy_route_binding.rs`, `legacy_statistics_contract.rs`, `legacy_ttl_mapping.rs`, `legacy_write_contract.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_capacity_mapping.rs`, `legacy_clear_contract.rs`, `legacy_json_value.rs`, `legacy_read_contract.rs`, `legacy_remove_contract.rs`, `legacy_route_binding.rs`, `legacy_statistics_contract.rs`, `legacy_ttl_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Src Compatibility interface composition
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write. For this module, compare closure over `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_capacity_mapping.rs`, `legacy_clear_contract.rs`, `legacy_json_value.rs`, `legacy_read_contract.rs`, `legacy_remove_contract.rs`, `legacy_route_binding.rs`, `legacy_statistics_contract.rs`, `legacy_ttl_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
