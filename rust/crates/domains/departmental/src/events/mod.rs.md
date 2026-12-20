<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_events.rs`, `budget_coordination_events.rs`, `definitions.rs`, `department_events.rs`, `envelope_reference.rs`, `event_version.rs`, `hierarchy_events.rs`, `internal_operation_events.rs`, `internal_service_events.rs`, `management_events.rs`, `membership_events.rs`, `reconciliation_events.rs`, `resource_assignment_events.rs`, `responsibility_centre_events.rs`, `restructuring_events.rs`, `validation.rs`. The pinned owner design declares `src/events/mod.rs` at line 2927.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_driver_events`, `budget_coordination_events`, `definitions`, `department_events`, `envelope_reference`, `event_version`, `hierarchy_events`, `internal_operation_events`, `internal_service_events`, `management_events`, `membership_events`, `reconciliation_events`, `resource_assignment_events`, `responsibility_centre_events`, `restructuring_events`, `validation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_driver_events.rs`, `budget_coordination_events.rs`, `definitions.rs`, `department_events.rs`, `envelope_reference.rs`, `event_version.rs`, `hierarchy_events.rs`, `internal_operation_events.rs`, `internal_service_events.rs`, `management_events.rs`, `membership_events.rs`, `reconciliation_events.rs`, `resource_assignment_events.rs`, `responsibility_centre_events.rs`, `restructuring_events.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Committed Departmental transitions
   ↓
Src Events interface composition
   ↓
Authorized subscribers
~~~

# Scalability

No semantic limit is imposed on valid events records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned snapshot, declared sort key and immutable ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page or stream via bounded buffers; stop at a durable checkpoint and never expose ignored authorization changes.

# Errors

Use typed outcomes for CursorExpired / IncompleteCoverage / ScopeDenied / UnsupportedRevision. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `event_id`, `operation_id`, `aggregate_ref`, `owner_revision`, `event_version`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Causal delivery and qualified projections (NotRun). At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score. For this module, compare closure over `allocation_driver_events.rs`, `budget_coordination_events.rs`, `definitions.rs`, `department_events.rs`, `envelope_reference.rs`, `event_version.rs`, `hierarchy_events.rs`, `internal_operation_events.rs`, `internal_service_events.rs`, `management_events.rs`, `membership_events.rs`, `reconciliation_events.rs`, `resource_assignment_events.rs`, `responsibility_centre_events.rs`, `restructuring_events.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
