<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `checkpoint_metrics.rs`, `conflict_metrics.rs`, `convergence_metrics.rs`, `pending_operations.rs`, `reconciliation_metrics.rs`, `replica_health.rs`, `replication_evidence.rs`, `replication_lag.rs`, `replication_metrics.rs`, `resource_metrics.rs`, `telemetry_binding.rs`, `transfer_progress.rs`. The pinned owner design declares `src/observability/mod.rs` at line 2382.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `checkpoint_metrics.rs`, `conflict_metrics.rs`, `convergence_metrics.rs`, `pending_operations.rs`, `reconciliation_metrics.rs`, `replica_health.rs`, `replication_evidence.rs`, `replication_lag.rs`, `replication_metrics.rs`, `resource_metrics.rs`, `telemetry_binding.rs`, `transfer_progress.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `checkpoint_metrics.rs`, `conflict_metrics.rs`, `convergence_metrics.rs`, `pending_operations.rs`, `reconciliation_metrics.rs`, `replica_health.rs`, `replication_evidence.rs`, `replication_lag.rs`, `replication_metrics.rs`, `resource_metrics.rs`, `telemetry_binding.rs`, `transfer_progress.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Src Observability interface composition
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible observability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. For this module, compare closure over `checkpoint_metrics.rs`, `conflict_metrics.rs`, `convergence_metrics.rs`, `pending_operations.rs`, `reconciliation_metrics.rs`, `replica_health.rs`, `replication_evidence.rs`, `replication_lag.rs`, `replication_metrics.rs`, `resource_metrics.rs`, `telemetry_binding.rs`, `transfer_progress.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
