<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `backlog_metrics.rs`, `delivery_latency.rs`, `delivery_metrics.rs`, `endpoint_health.rs`, `failure_metrics.rs`, `queue_depth.rs`, `retry_metrics.rs`, `telemetry_binding.rs`, `tenant_projection.rs`, `uncertain_delivery_metrics.rs`. The pinned owner design declares `src/observability/mod.rs` at line 1671.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. Expose the mapped local interfaces: `backlog_metrics.rs`, `delivery_latency.rs`, `delivery_metrics.rs`, `endpoint_health.rs`, `failure_metrics.rs`, `queue_depth.rs`, `retry_metrics.rs`, `telemetry_binding.rs`, `tenant_projection.rs`, `uncertain_delivery_metrics.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `backlog_metrics.rs`, `delivery_latency.rs`, `delivery_metrics.rs`, `endpoint_health.rs`, `failure_metrics.rs`, `queue_depth.rs`, `retry_metrics.rs`, `telemetry_binding.rs`, `tenant_projection.rs`, `uncertain_delivery_metrics.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
sanitized operational data and bounded queue state
   ↓
Src Observability interface composition
   ↓
webhook operators and verification consumers
~~~

# Scalability

No semantic limit is imposed on eligible observability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fill one tenant queue with synthetic messages. Record a scoped pressure outcome without erasing durable records or blocking another tenant; do not contact live recipients. For this module, compare closure over `backlog_metrics.rs`, `delivery_latency.rs`, `delivery_metrics.rs`, `endpoint_health.rs`, `failure_metrics.rs`, `queue_depth.rs`, `retry_metrics.rs`, `telemetry_binding.rs`, `tenant_projection.rs`, `uncertain_delivery_metrics.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
