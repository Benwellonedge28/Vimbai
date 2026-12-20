<!-- Src Scorecards interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `financial_perspective.rs`, `measure_assignment.rs`, `operational_perspective.rs`, `risk_perspective.rs`, `score_reference.rs`, `scorecard_definition.rs`, `scorecard_review.rs`, `scorecard_revision.rs`, `service_perspective.rs`, `sustainability_perspective.rs`, `verification.rs`, `weighting_policy.rs`, `workforce_perspective.rs`. The pinned owner design declares `src/scorecards/mod.rs` at line 2089.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `financial_perspective`, `measure_assignment`, `operational_perspective`, `risk_perspective`, `score_reference`, `scorecard_definition`, `scorecard_review`, `scorecard_revision`, `service_perspective`, `sustainability_perspective`, `verification`, `weighting_policy`, `workforce_perspective`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `financial_perspective.rs`, `measure_assignment.rs`, `operational_perspective.rs`, `risk_perspective.rs`, `score_reference.rs`, `scorecard_definition.rs`, `scorecard_review.rs`, `scorecard_revision.rs`, `service_perspective.rs`, `sustainability_perspective.rs`, `verification.rs`, `weighting_policy.rs`, `workforce_perspective.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Measurement and risk evidence owners
   ↓
Src Scorecards interface composition
   ↓
Departmental accountable reviewers
~~~

# Scalability

No semantic limit is imposed on valid scorecards records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by measure/fact revision, period, scoped stable ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scorecard_revision`, `perspective`, `metric_ref`, `weight`, `coverage`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Financial attribution and shared performance (NotRun). Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states. For this module, compare closure over `financial_perspective.rs`, `measure_assignment.rs`, `operational_perspective.rs`, `risk_perspective.rs`, `score_reference.rs`, `scorecard_definition.rs`, `scorecard_review.rs`, `scorecard_revision.rs`, `service_perspective.rs`, `sustainability_perspective.rs`, `verification.rs`, `weighting_policy.rs`, `workforce_perspective.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
