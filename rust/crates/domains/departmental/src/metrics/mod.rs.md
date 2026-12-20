<!-- Src Metrics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_utilisation_reference.rs`, `capacity_utilisation.rs`, `contribution_margin_reference.rs`, `cost_efficiency_reference.rs`, `expenditure_variance_reference.rs`, `fte_reference.rs`, `headcount_reference.rs`, `internal_service_backlog.rs`, `labour_utilisation.rs`, `metric_context.rs`, `metric_definition.rs`, `resource_efficiency.rs`, `responsibility_coverage.rs`, `service_delivery_metrics.rs`, `service_quality_metrics.rs`, `verification.rs`. The pinned owner design declares `src/metrics/mod.rs` at line 2835.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`budget_utilisation_reference`, `capacity_utilisation`, `contribution_margin_reference`, `cost_efficiency_reference`, `expenditure_variance_reference`, `fte_reference`, `headcount_reference`, `internal_service_backlog`, `labour_utilisation`, `metric_context`, `metric_definition`, `resource_efficiency`, `responsibility_coverage`, `service_delivery_metrics`, `service_quality_metrics`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `budget_utilisation_reference.rs`, `capacity_utilisation.rs`, `contribution_margin_reference.rs`, `cost_efficiency_reference.rs`, `expenditure_variance_reference.rs`, `fte_reference.rs`, `headcount_reference.rs`, `internal_service_backlog.rs`, `labour_utilisation.rs`, `metric_context.rs`, `metric_definition.rs`, `resource_efficiency.rs`, `responsibility_coverage.rs`, `service_delivery_metrics.rs`, `service_quality_metrics.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified service, Accounting, Budgeting and HR observations
   ↓
Src Metrics interface composition
   ↓
Departmental metrics and Reporting
~~~

# Scalability

No semantic limit is imposed on valid metrics records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned snapshot, declared sort key and immutable ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page or stream via bounded buffers; stop at a durable checkpoint and never expose ignored authorization changes.

# Errors

Use typed outcomes for CursorExpired / IncompleteCoverage / ScopeDenied / UnsupportedRevision. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `metric_ref`, `definition_revision`, `window`, `numerator_ref`, `denominator_ref`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Causal delivery and qualified projections (NotRun). At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score. For this module, compare closure over `budget_utilisation_reference.rs`, `capacity_utilisation.rs`, `contribution_margin_reference.rs`, `cost_efficiency_reference.rs`, `expenditure_variance_reference.rs`, `fte_reference.rs`, `headcount_reference.rs`, `internal_service_backlog.rs`, `labour_utilisation.rs`, `metric_context.rs`, `metric_definition.rs`, `resource_efficiency.rs`, `responsibility_coverage.rs`, `service_delivery_metrics.rs`, `service_quality_metrics.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
