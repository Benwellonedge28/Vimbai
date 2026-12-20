<!-- Src Intelligence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `abnormal_repair_cost_signals.rs`, `excessive_downtime_signals.rs`, `intelligence_context.rs`, `overdue_service_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `resource_conflict_signals.rs`, `spare_part_shortage_signals.rs`, `warranty_opportunity_signals.rs`. The pinned owner design declares `src/intelligence/mod.rs` at line 2859.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. Expose the mapped local interfaces: `abnormal_consumption_signals.rs`, `abnormal_repair_cost_signals.rs`, `deterioration_signals.rs`, `excessive_downtime_signals.rs`, `feedback.rs`, `intelligence_context.rs`, `maintenance_interval_review.rs`, `overdue_service_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `recurring_failure_signals.rs`, `replacement_opportunity_signals.rs`, `resource_conflict_signals.rs`, `safety_hold_signals.rs`, `spare_part_shortage_signals.rs`, `warranty_opportunity_signals.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `abnormal_repair_cost_signals.rs`, `excessive_downtime_signals.rs`, `intelligence_context.rs`, `overdue_service_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `resource_conflict_signals.rs`, `spare_part_shortage_signals.rs`, `warranty_opportunity_signals.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified maintenance records and documented business cutoffs
   ↓
Src Intelligence interface composition
   ↓
maintenance review and qualified performance reporting
~~~

# Scalability

No semantic limit is imposed on eligible intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs. For this module, compare closure over `abnormal_repair_cost_signals.rs`, `excessive_downtime_signals.rs`, `intelligence_context.rs`, `overdue_service_signals.rs`, `recommendation_context.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `resource_conflict_signals.rs`, `spare_part_shortage_signals.rs`, `warranty_opportunity_signals.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
