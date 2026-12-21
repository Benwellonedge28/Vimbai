<!-- Projects resource plan contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/planning/resource_plan.rs` responsibility in the Projects design. Represent planned demand, skilled capacity source and qualified availability separately; overcommitment blocks or requires explicit replan. Design-only at the pinned repository revision.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence; no external dispatch, physical control, or financial effect.

# Invariants

Represent planned demand, skilled capacity source and qualified availability separately; overcommitment blocks or requires explicit replan. Accept the applicable `ProjectId, PlanRevision, RequirementCut, CalendarRef, DependencyCut` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Approved initiation, draft baselines and scoped planning inputs
   ↓
Projects resource plan contract
   ↓
Qualified planning candidate or approved version
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `CutMismatch, InfeasibleConstraint or MissingReference` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProjectId, PlanRevision, RequirementCut, CalendarRef, DependencyCut` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** **Planning / NotRun.** Cost assumptions and work scope use different revisions. Flag incompatibility and keep prior approved plan. A complete candidate still cannot start execution without release. Verify the resource plan result tracks its own scoped evidence; an unavailable owner result stays unresolved.
