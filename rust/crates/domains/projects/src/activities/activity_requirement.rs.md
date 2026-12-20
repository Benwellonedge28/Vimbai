<!-- Projects activity requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/activities/activity_requirement.rs` responsibility in the Projects design. Bind approved requirement revision and acceptance evidence to the activity without owning requirement governance. Design-only at the pinned repository revision.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Bind approved requirement revision and acceptance evidence to the activity without owning requirement governance. Accept the applicable `ActivityId, WorkPackageId, CalendarRevision, ActivityRevision, AcceptanceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Authorized work package and resource/check evidence
   ↓
Projects activity requirement contract
   ↓
Activity state or approved work record
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `InvalidStatus, CheckIncomplete or CalendarMismatch` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ActivityId, WorkPackageId, CalendarRevision, ActivityRevision, AcceptanceRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** **Activities / NotRun.** An activity displays 100% but mandatory checklist evidence is pending. It may be submitted but not accepted. Scheduler restart does not duplicate the recurring occurrence. Verify the activity requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
