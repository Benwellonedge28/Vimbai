# Ownership

This file owns the planned `src/planning/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Publish versioned planning candidates and approved cuts without inferring execution or ledger readiness.

Design-only at the pinned repository revision.

Exact owner placement: `src/planning/mod.rs`, pinned master line 900.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Publish versioned planning candidates and approved cuts without inferring execution or ledger readiness. Accept the applicable `ProjectId, PlanRevision, RequirementCut, CalendarRef, DependencyCut` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Plan edition remains frozen for qualified forecast and update creates a separate edition rather than rewriting old evidence.

# Integration

```text
Approved initiation, draft baselines and scoped planning inputs
   ↓
Projects planning/mod
   ↓
Qualified planning candidate or approved version
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

File-specific proposed acceptance (NotRun): R1 plans USD100, R2 suggests USD120. Re-run R1 and obtain USD100; current draft R2 does not become approved.

Original acceptance context: Use [PRJ112-04](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-04) and focused positive/negative tests of the specific file rule: Publish versioned planning candidates and approved cuts without inferring execution or ledger readiness. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
