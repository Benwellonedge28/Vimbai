<!-- Src Health interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `dependency_health_projection.rs`, `deployment_health_projection.rs`, `health_freshness.rs`, `health_observation_binding.rs`, `health_reference.rs`, `health_scope.rs`, `health_status.rs`, `health_summary.rs`, `maintenance_health_binding.rs`, `service_health_projection.rs`. The pinned owner design declares `src/health/mod.rs` at line 1989.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. Expose only the mapped local interfaces: `dependency_health_projection.rs`, `deployment_health_projection.rs`, `health_freshness.rs`, `health_observation_binding.rs`, `health_reference.rs`, `health_scope.rs`, `health_status.rs`, `health_summary.rs`, `maintenance_health_binding.rs`, `service_health_projection.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `dependency_health_projection.rs`, `deployment_health_projection.rs`, `health_freshness.rs`, `health_observation_binding.rs`, `health_reference.rs`, `health_scope.rs`, `health_status.rs`, `health_summary.rs`, `maintenance_health_binding.rs`, `service_health_projection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped operational readings and configured allocation policy
   ↓
Src Health interface composition
   ↓
operator projection and maintenance review
~~~

# Scalability

No semantic limit is imposed on eligible health module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HealthUnknown`, `PolicyMissing`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_ref`, `health_basis`, `evidence_time`, `budget_edition`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A legacy catalogue row shows healthy with a current render timestamp but absent live evidence. Qualified status remains unknown. For this module, compare closure over `dependency_health_projection.rs`, `deployment_health_projection.rs`, `health_freshness.rs`, `health_observation_binding.rs`, `health_reference.rs`, `health_scope.rs`, `health_status.rs`, `health_summary.rs`, `maintenance_health_binding.rs`, `service_health_projection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
