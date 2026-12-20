<!-- Communication plan; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped communication plan boundary. Define intended audience and cadence without making actual external sends; approved channels and visibility remain distinct.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Define intended audience and cadence without making actual external sends; approved channels and visibility remain distinct. Accept the applicable `ProjectId, PlanRevision, RequirementCut, CalendarRef, DependencyCut` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Approved initiation, draft baselines and scoped planning inputs
   ↓
Communication plan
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

Version relevant `ProjectId, PlanRevision, RequirementCut, CalendarRef, DependencyCut` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified communication plan record followed by a minimal counterexample violating this rule: Define intended audience and cadence without making actual external sends; approved channels and visibility remain distinct. Assert changed references only on the allowed branch and no extra owner effects after replay.
