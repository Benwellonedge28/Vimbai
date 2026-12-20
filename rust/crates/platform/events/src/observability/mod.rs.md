<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `checkpoint_metrics.rs`, `consumer_metrics.rs`, `dead_letter_metrics.rs`, `delivery_metrics.rs`, `diagnostic_binding.rs`, `event_metrics.rs`, `observability_provider.rs`, `publication_metrics.rs`, `queue_metrics.rs`, `realtime_metrics.rs`, `retry_metrics.rs`, `stream_lag_metrics.rs`, `subscription_metrics.rs`, `tracing_binding.rs`, `transport_metrics.rs`. The pinned owner design declares `src/observability/mod.rs` at line 2215.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `checkpoint_metrics.rs`, `consumer_metrics.rs`, `dead_letter_metrics.rs`, `delivery_metrics.rs`, `diagnostic_binding.rs`, `event_metrics.rs`, `observability_provider.rs`, `publication_metrics.rs`, `queue_metrics.rs`, `realtime_metrics.rs`, `retry_metrics.rs`, `stream_lag_metrics.rs`, `subscription_metrics.rs`, `tracing_binding.rs`, `transport_metrics.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `checkpoint_metrics.rs`, `consumer_metrics.rs`, `dead_letter_metrics.rs`, `delivery_metrics.rs`, `diagnostic_binding.rs`, `event_metrics.rs`, `observability_provider.rs`, `publication_metrics.rs`, `queue_metrics.rs`, `realtime_metrics.rs`, `retry_metrics.rs`, `stream_lag_metrics.rs`, `subscription_metrics.rs`, `tracing_binding.rs`, `transport_metrics.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Src Observability interface composition
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible observability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. For this module, compare closure over `checkpoint_metrics.rs`, `consumer_metrics.rs`, `dead_letter_metrics.rs`, `delivery_metrics.rs`, `diagnostic_binding.rs`, `event_metrics.rs`, `observability_provider.rs`, `publication_metrics.rs`, `queue_metrics.rs`, `realtime_metrics.rs`, `retry_metrics.rs`, `stream_lag_metrics.rs`, `subscription_metrics.rs`, `tracing_binding.rs`, `transport_metrics.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
