<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `connector_metrics.rs`, `cost_observations.rs`, `failure_metrics.rs`, `integration_observation.rs`, `latency_metrics.rs`, `operation_metrics.rs`, `provider_metrics.rs`, `resource_observations.rs`, `throughput_metrics.rs`. The pinned owner design declares `src/observability/mod.rs` at line 2471.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `connector_metrics.rs`, `cost_observations.rs`, `failure_metrics.rs`, `health/`, `integration_observation.rs`, `latency_metrics.rs`, `operation_metrics.rs`, `provider_metrics.rs`, `resource_observations.rs`, `throughput_metrics.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `connector_metrics.rs`, `cost_observations.rs`, `failure_metrics.rs`, `integration_observation.rs`, `latency_metrics.rs`, `operation_metrics.rs`, `provider_metrics.rs`, `resource_observations.rs`, `throughput_metrics.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved synthetic observations and closed fixture interfaces
   ↓
Src Observability interface composition
   ↓
integration verification and operators
~~~

# Scalability

No semantic limit is imposed on eligible observability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Legacy GraphQL returns a canned journal-created success. A conformance test with no Ledger Services receipt reports not posted and makes no owner write. For this module, compare closure over `connector_metrics.rs`, `cost_observations.rs`, `failure_metrics.rs`, `integration_observation.rs`, `latency_metrics.rs`, `operation_metrics.rs`, `provider_metrics.rs`, `resource_observations.rs`, `throughput_metrics.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
