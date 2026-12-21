<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `action_metrics.rs`, `active_alert_metrics.rs`, `alert_service_health.rs`, `checkpoint_metrics.rs`, `degraded_state.rs`, `diagnostics_binding.rs`, `escalation_metrics.rs`, `evaluation_health.rs`, `evaluation_lag_metrics.rs`, `evaluation_metrics.rs`, `event_health_binding.rs`, `generation_metrics.rs`, `health_report.rs`, `observation_source_health.rs`, `occurrence_metrics.rs`, `readiness.rs`, `storage_health_binding.rs`, `suppression_metrics.rs`, `tracing_binding.rs`. The pinned owner design declares `src/observability/mod.rs` at line 2178.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `action_metrics.rs`, `active_alert_metrics.rs`, `alert_service_health.rs`, `checkpoint_metrics.rs`, `degraded_state.rs`, `diagnostics_binding.rs`, `escalation_health.rs`, `escalation_metrics.rs`, `evaluation_health.rs`, `evaluation_lag_metrics.rs`, `evaluation_metrics.rs`, `event_health_binding.rs`, `generation_metrics.rs`, `health_report.rs`, `notification_health_binding.rs`, `observation_source_health.rs`, `occurrence_metrics.rs`, `readiness.rs`, `storage_health_binding.rs`, `suppression_metrics.rs`, `tracing_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `action_metrics.rs`, `active_alert_metrics.rs`, `alert_service_health.rs`, `checkpoint_metrics.rs`, `degraded_state.rs`, `diagnostics_binding.rs`, `escalation_metrics.rs`, `evaluation_health.rs`, `evaluation_lag_metrics.rs`, `evaluation_metrics.rs`, `event_health_binding.rs`, `generation_metrics.rs`, `health_report.rs`, `observation_source_health.rs`, `occurrence_metrics.rs`, `readiness.rs`, `storage_health_binding.rs`, `suppression_metrics.rs`, `tracing_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Src Observability interface composition
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible observability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events. For this module, compare closure over `action_metrics.rs`, `active_alert_metrics.rs`, `alert_service_health.rs`, `checkpoint_metrics.rs`, `degraded_state.rs`, `diagnostics_binding.rs`, `escalation_metrics.rs`, `evaluation_health.rs`, `evaluation_lag_metrics.rs`, `evaluation_metrics.rs`, `event_health_binding.rs`, `generation_metrics.rs`, `health_report.rs`, `observation_source_health.rs`, `occurrence_metrics.rs`, `readiness.rs`, `storage_health_binding.rs`, `suppression_metrics.rs`, `tracing_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
