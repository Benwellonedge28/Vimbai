<!-- Src Metrics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability_metrics.rs`, `backlog_metrics.rs`, `emergency_work_ratio.rs`, `equipment_effectiveness_reference.rs`, `maintainability_metrics.rs`, `maintenance_compliance.rs`, `maintenance_cost_reference.rs`, `metric_context.rs`, `metric_definition.rs`, `operating_exposure.rs`, `preventive_work_ratio.rs`, `reliability_metrics.rs`, `repeat_failure_metrics.rs`, `schedule_compliance.rs`, `verification.rs`. The pinned owner design declares `src/metrics/mod.rs` at line 2811.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. Expose the mapped local interfaces: `availability_metrics.rs`, `backlog_metrics.rs`, `emergency_work_ratio.rs`, `equipment_effectiveness_reference.rs`, `maintainability_metrics.rs`, `maintenance_compliance.rs`, `maintenance_cost_reference.rs`, `metric_context.rs`, `metric_definition.rs`, `operating_exposure.rs`, `preventive_work_ratio.rs`, `reliability_metrics.rs`, `repeat_failure_metrics.rs`, `schedule_compliance.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `availability_metrics.rs`, `backlog_metrics.rs`, `emergency_work_ratio.rs`, `equipment_effectiveness_reference.rs`, `maintainability_metrics.rs`, `maintenance_compliance.rs`, `maintenance_cost_reference.rs`, `metric_context.rs`, `metric_definition.rs`, `operating_exposure.rs`, `preventive_work_ratio.rs`, `reliability_metrics.rs`, `repeat_failure_metrics.rs`, `schedule_compliance.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Src Metrics interface composition
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible metrics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. For this module, compare closure over `availability_metrics.rs`, `backlog_metrics.rs`, `emergency_work_ratio.rs`, `equipment_effectiveness_reference.rs`, `maintainability_metrics.rs`, `maintenance_compliance.rs`, `maintenance_cost_reference.rs`, `metric_context.rs`, `metric_definition.rs`, `operating_exposure.rs`, `preventive_work_ratio.rs`, `reliability_metrics.rs`, `repeat_failure_metrics.rs`, `schedule_compliance.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
