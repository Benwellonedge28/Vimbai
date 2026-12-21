<!-- Src Health interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `component_status.rs`, `degraded_status.rs`, `health_response_binding.rs`, `liveness.rs`, `local_health.rs`, `profile_status.rs`, `readiness.rs`, `startup_status.rs`, `storage_status.rs`. The pinned owner design declares `src/health/mod.rs` at line 1629.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Expose the mapped local interfaces: `component_status.rs`, `degraded_status.rs`, `health_response_binding.rs`, `liveness.rs`, `local_health.rs`, `profile_status.rs`, `readiness.rs`, `startup_status.rs`, `storage_status.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `component_status.rs`, `degraded_status.rs`, `health_response_binding.rs`, `liveness.rs`, `local_health.rs`, `profile_status.rs`, `readiness.rs`, `startup_status.rs`, `storage_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped operational observations and synthetic fixtures
   ↓
Src Health interface composition
   ↓
runtime status and safe verification
~~~

# Scalability

No semantic limit is imposed on eligible health module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct. For this module, compare closure over `component_status.rs`, `degraded_status.rs`, `health_response_binding.rs`, `liveness.rs`, `local_health.rs`, `profile_status.rs`, `readiness.rs`, `startup_status.rs`, `storage_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
