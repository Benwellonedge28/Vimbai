<!-- Src Intelligence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_anomaly_signals.rs`, `budget_variance_signals.rs`, `excessive_expenditure_signals.rs`, `feedback.rs`, `hierarchy_anomaly_signals.rs`, `intelligence_context.rs`, `management_vacancy_signals.rs`, `overlapping_responsibility_signals.rs`, `performance_deterioration_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `recurring_service_failure_signals.rs`, `resource_shortage_signals.rs`, `restructuring_opportunity.rs`, `service_backlog_signals.rs`, `shared_service_opportunity.rs`, `unassigned_responsibility_signals.rs`, `unused_capacity_signals.rs`. The pinned owner design declares `src/intelligence/mod.rs` at line 2875.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_anomaly_signals`, `budget_variance_signals`, `excessive_expenditure_signals`, `feedback`, `hierarchy_anomaly_signals`, `intelligence_context`, `management_vacancy_signals`, `overlapping_responsibility_signals`, `performance_deterioration_signals`, `recommendation_context`, `recommendation_explanation`, `recommendation_validation`, `recurring_service_failure_signals`, `resource_shortage_signals`, `restructuring_opportunity`, `service_backlog_signals`, `shared_service_opportunity`, `unassigned_responsibility_signals`, `unused_capacity_signals`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_anomaly_signals.rs`, `budget_variance_signals.rs`, `excessive_expenditure_signals.rs`, `feedback.rs`, `hierarchy_anomaly_signals.rs`, `intelligence_context.rs`, `management_vacancy_signals.rs`, `overlapping_responsibility_signals.rs`, `performance_deterioration_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `recurring_service_failure_signals.rs`, `resource_shortage_signals.rs`, `restructuring_opportunity.rs`, `service_backlog_signals.rs`, `shared_service_opportunity.rs`, `unassigned_responsibility_signals.rs`, `unused_capacity_signals.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified Departmental facts and measures
   ↓
Src Intelligence interface composition
   ↓
Human-reviewed recommendations
~~~

# Scalability

No semantic limit is imposed on valid intelligence records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `signal_id`, `rule_revision`, `snapshot`, `source_refs`, `confidence`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Model and measurement applicability (NotRun). A forecast and a measured result both show 12 with different periods or units; do not qualify them as comparable. Evidence missing for half the population must yield explicitly incomplete coverage; a recommendation, model or environmental target creates no authoritative outcome. For this module, compare closure over `allocation_anomaly_signals.rs`, `budget_variance_signals.rs`, `excessive_expenditure_signals.rs`, `feedback.rs`, `hierarchy_anomaly_signals.rs`, `intelligence_context.rs`, `management_vacancy_signals.rs`, `overlapping_responsibility_signals.rs`, `performance_deterioration_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `recurring_service_failure_signals.rs`, `resource_shortage_signals.rs`, `restructuring_opportunity.rs`, `service_backlog_signals.rs`, `shared_service_opportunity.rs`, `unassigned_responsibility_signals.rs`, `unused_capacity_signals.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
