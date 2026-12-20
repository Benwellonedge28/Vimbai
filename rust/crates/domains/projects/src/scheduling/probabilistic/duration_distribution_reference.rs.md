<!-- Projects duration distribution reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/scheduling/probabilistic/duration_distribution_reference.rs` responsibility in the Projects design. Link approved duration distribution and exact parameter/units from supplying calculation authority, preserving missing uncertainty evidence. Design-only at the pinned repository revision.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence; no external dispatch, physical control, or financial effect.

# Invariants

Link approved duration distribution and exact parameter/units from supplying calculation authority, preserving missing uncertainty evidence. Accept the applicable `ScheduleRevision, CalendarRef, DependencyCut, ActivityCut, AssumptionRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Approved activity, calendars, dependencies and resource cuts
   ↓
Projects duration distribution reference contract
   ↓
Deterministic schedule candidate or infeasibility
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `IncompleteEvidence, CalendarMismatch or NoFeasibleSchedule` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ScheduleRevision, CalendarRef, DependencyCut, ActivityCut, AssumptionRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** **Scheduling / NotRun.** With an uninterrupted working calendar, FS A duration 2 and B duration 3 yields completion at time 5, both on the critical path for this simple fixture. Approved cutoff 4 yields an infeasible deadline, not rewritten durations. Incremental results must match full rebuild. Verify the duration distribution reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
