<!-- Schedule Change; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/changes/schedule_change.rs` responsibility in the pinned owning design. Recompute affected plan against exact dependencies/calendar and preserve old baseline until authorized revision comparison and activation. The planned target `src/changes/schedule_change.rs` is declared in its pinned owner design, line 1730.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Recompute affected plan against exact dependencies/calendar and preserve old baseline until authorized revision comparison and activation. Accept the applicable `ChangeId, BaseRevision, ImpactCut, ProposedRevision, ApprovalRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Candidate change with cross-owner impacts
   ↓
Schedule Change
   ↓
Staged change or verified authorized apply
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `ImpactUnverified, StaleApproval or UnknownOutcome` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ChangeId, BaseRevision, ImpactCut, ProposedRevision, ApprovalRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** Original suite case: An approved change for baseline A conflicts after independently approved baseline B becomes active. Never apply it by rebuilding against B silently. Retain both versions and requalify the dependent schedule and cost evidence. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Recompute affected plan against exact dependencies/calendar and preserve old baseline until authorized revision comparison and activation.
