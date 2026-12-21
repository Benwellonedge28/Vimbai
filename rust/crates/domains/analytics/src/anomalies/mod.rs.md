<!-- Src Anomalies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anomaly.rs`, `anomaly_context.rs`, `anomaly_definition.rs`, `anomaly_detection_request.rs`, `anomaly_evidence.rs`, `anomaly_methodology.rs`, `anomaly_resolution_reference.rs`, `anomaly_review.rs`, `anomaly_severity.rs`, `duplicate_pattern.rs`, `relationship_anomaly.rs`, `seasonal_anomaly.rs`, `statistical_anomaly_reference.rs`, `threshold_anomaly.rs`, `trend_anomaly.rs`. The pinned owner design declares `src/anomalies/mod.rs` at line 2470.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Expose these mapped children: `anomaly.rs`, `anomaly_context.rs`, `anomaly_definition.rs`, `anomaly_detection_request.rs`, `anomaly_evidence.rs`, `anomaly_methodology.rs`, `anomaly_resolution_reference.rs`, `anomaly_review.rs`, `anomaly_severity.rs`, `duplicate_pattern.rs`, `relationship_anomaly.rs`, `seasonal_anomaly.rs`, `statistical_anomaly_reference.rs`, `threshold_anomaly.rs`, `trend_anomaly.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `anomaly.rs`, `anomaly_context.rs`, `anomaly_definition.rs`, `anomaly_detection_request.rs`, `anomaly_evidence.rs`, `anomaly_methodology.rs`, `anomaly_resolution_reference.rs`, `anomaly_review.rs`, `anomaly_severity.rs`, `duplicate_pattern.rs`, `relationship_anomaly.rs`, `seasonal_anomaly.rs`, `statistical_anomaly_reference.rs`, `threshold_anomaly.rs`, `trend_anomaly.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Src Anomalies interface composition
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible anomalies module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. For this module, compare closure over `anomaly.rs`, `anomaly_context.rs`, `anomaly_definition.rs`, `anomaly_detection_request.rs`, `anomaly_evidence.rs`, `anomaly_methodology.rs`, `anomaly_resolution_reference.rs`, `anomaly_review.rs`, `anomaly_severity.rs`, `duplicate_pattern.rs`, `relationship_anomaly.rs`, `seasonal_anomaly.rs`, `statistical_anomaly_reference.rs`, `threshold_anomaly.rs`, `trend_anomaly.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
