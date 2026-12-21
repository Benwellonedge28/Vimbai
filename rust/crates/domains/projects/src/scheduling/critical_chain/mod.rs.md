# Ownership

This file owns the planned `src/scheduling/critical_chain/mod.rs` responsibility in the [Projects design](../../../PROJECTS-DESIGN.md). Expose critical-chain planning result and assumptions; it does not reschedule work or authorize a resource purchase.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../../PROJECTS-DESIGN.md) at source line 1075; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Expose critical-chain planning result and assumptions; it does not reschedule work or authorize a resource purchase. Accept the applicable `ScheduleRevision, CalendarRef, DependencyCut, ActivityCut, AssumptionRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Reconciliation rule: Critical-chain planning view binds each buffer report to its input schedule, resource assumptions and calculation edition; candidate buffer values do not alter the approved baseline. Explicit child contracts: `buffer_monitoring.rs`, `chain_selection.rs`, `feeding_buffer.rs`, `project_buffer.rs`, `resource_constraint.rs`.

# Integration

```text
Approved activity, calendars, dependencies and resource cuts
   ↓
Projects scheduling/critical_chain/mod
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

File-specific acceptance (NotRun): Given candidate schedule C2 reports buffer 3 days against prior baseline B1 buffer 2, expose both labelled and retain B1 unchanged.

Use [PRJ112-08](../../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-08) and focused positive/negative tests of the specific file rule: Expose critical-chain planning result and assumptions; it does not reschedule work or authorize a resource purchase. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
