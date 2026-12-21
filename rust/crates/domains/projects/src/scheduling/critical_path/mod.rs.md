# Ownership

This file owns the planned `src/scheduling/critical_path/mod.rs` responsibility in the [Projects design](../../../PROJECTS-DESIGN.md). Coordinate qualified critical-path I/O; reuse Common calendar and appropriate pure Calculations without prescribing business release.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../../PROJECTS-DESIGN.md) at source line 1062; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Coordinate qualified critical-path I/O; reuse Common calendar and appropriate pure Calculations without prescribing business release. Accept the applicable `ScheduleRevision, CalendarRef, DependencyCut, ActivityCut, AssumptionRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Reconciliation rule: Critical-path result binds task dependency cut and calendar version, so changing the calendar requires a distinct result rather than rewriting a saved result. Explicit child contracts: `backward_pass.rs`, `critical_activity.rs`, `critical_path_result.rs`, `earliest_finish.rs`, `earliest_start.rs`, `forward_pass.rs`, `free_float.rs`, `latest_finish.rs`, `latest_start.rs`, `total_float.rs`.

# Integration

```text
Approved activity, calendars, dependencies and resource cuts
   ↓
Projects scheduling/critical_path/mod
   ↓
Deterministic schedule candidate or infeasibility
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

File-specific acceptance (NotRun): Given an ordinary office task chain at calendar C1 with duration 5 days and C2 result 6 days, show both results with distinct cuts.

Use [PRJ112-08](../../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-08) and focused positive/negative tests of the specific file rule: Coordinate qualified critical-path I/O; reuse Common calendar and appropriate pure Calculations without prescribing business release. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
