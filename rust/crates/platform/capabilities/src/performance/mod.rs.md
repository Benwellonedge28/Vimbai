<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_resolution.rs`, `bounded_graph_processing.rs`, `cache_contract.rs`, `dependency_memoisation.rs`, `incremental_resolution.rs`, `lazy_discovery.rs`, `registry_indexing.rs`, `resource_budget.rs`, `snapshot_reuse.rs`. The pinned owner design declares `src/performance/mod.rs` at line 2152.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. Expose the mapped local interfaces: `batch_resolution.rs`, `bounded_graph_processing.rs`, `cache_contract.rs`, `dependency_memoisation.rs`, `incremental_resolution.rs`, `lazy_discovery.rs`, `registry_indexing.rs`, `resource_budget.rs`, `snapshot_reuse.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `batch_resolution.rs`, `bounded_graph_processing.rs`, `cache_contract.rs`, `dependency_memoisation.rs`, `incremental_resolution.rs`, `lazy_discovery.rs`, `registry_indexing.rs`, `resource_budget.rs`, `snapshot_reuse.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Src Performance interface composition
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible performance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unexpected health response formerly defaulted to full layout. Preserve legacy presentation if needed, but mark provider readiness unknown and admit no protected effect on that evidence. For this module, compare closure over `batch_resolution.rs`, `bounded_graph_processing.rs`, `cache_contract.rs`, `dependency_memoisation.rs`, `incremental_resolution.rs`, `lazy_discovery.rs`, `registry_indexing.rs`, `resource_budget.rs`, `snapshot_reuse.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
