# Ownership

This file owns the planned `src/activities/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Expose activity records and eligible transitions; do not perform assignment scheduling, payroll or posting implicitly.

Design-only at the pinned repository revision.

Exact owner placement: `src/activities/mod.rs`, pinned master line 994.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Expose activity records and eligible transitions; do not perform assignment scheduling, payroll or posting implicitly. Accept the applicable `ActivityId, WorkPackageId, CalendarRevision, ActivityRevision, AcceptanceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Expose planned, in-progress and independently accepted activity facts by exact edition.

# Integration

```text
Authorized work package and resource/check evidence
   ↓
Projects activities/mod
   ↓
Activity state or approved work record
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

File-specific proposed acceptance (NotRun): Activity A is planned for seven units and owner verifies three. Show three accepted, preserve seven planned, and do not mark complete.

Original acceptance context: Use [PRJ112-06](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-06) and focused positive/negative tests of the specific file rule: Expose activity records and eligible transitions; do not perform assignment scheduling, payroll or posting implicitly. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
