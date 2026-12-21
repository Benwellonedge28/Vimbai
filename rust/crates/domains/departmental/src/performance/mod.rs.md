<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `efficiency_reference.rs`, `financial_performance_reference.rs`, `operational_performance.rs`, `performance_context.rs`, `performance_definition.rs`, `performance_exception.rs`, `performance_measure.rs`, `performance_period.rs`, `performance_review.rs`, `productivity_reference.rs`, `quality_performance_reference.rs`, `resource_performance.rs`, `service_performance.rs`, `target_comparison.rs`, `verification.rs`. The pinned owner design declares `src/performance/mod.rs` at line 2040.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `efficiency_reference`, `financial_performance_reference`, `operational_performance`, `performance_context`, `performance_definition`, `performance_exception`, `performance_measure`, `performance_period`, `performance_review`, `productivity_reference`, `quality_performance_reference`, `resource_performance`, `service_performance`, `target_comparison`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `efficiency_reference.rs`, `financial_performance_reference.rs`, `operational_performance.rs`, `performance_context.rs`, `performance_definition.rs`, `performance_exception.rs`, `performance_measure.rs`, `performance_period.rs`, `performance_review.rs`, `productivity_reference.rs`, `quality_performance_reference.rs`, `resource_performance.rs`, `service_performance.rs`, `target_comparison.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Measure owners and official outcomes
   ↓
Src Performance interface composition
   ↓
Departmental performance review
~~~

# Scalability

No semantic limit is imposed on valid performance records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by measure/fact revision, period, scoped stable ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `definition_revision`, `period`, `value`, `unit`, `coverage`, `source_refs`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Financial attribution and shared performance (NotRun). Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states. For this module, compare closure over `efficiency_reference.rs`, `financial_performance_reference.rs`, `operational_performance.rs`, `performance_context.rs`, `performance_definition.rs`, `performance_exception.rs`, `performance_measure.rs`, `performance_period.rs`, `performance_review.rs`, `productivity_reference.rs`, `quality_performance_reference.rs`, `resource_performance.rs`, `service_performance.rs`, `target_comparison.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
