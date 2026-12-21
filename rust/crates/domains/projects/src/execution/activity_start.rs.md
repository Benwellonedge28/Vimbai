<!-- Activity start; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/execution/activity_start.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Start one released activity at a verified effective cut, checking dependencies and current permission. Duplicate request reuses result. Design-only at the pinned repository revision. The pinned owner design declares `src/execution/activity_start.rs` at line 1536.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

An execution-start observation is not qualified activity completion or independent resource use. Start one released activity at a verified effective cut, checking dependencies and current permission. Duplicate request reuses result. Accept the applicable `ReleaseId, ActivityRevision, OperationId, EvidenceRef, ApprovedExtent` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Authorized release, site facts and acceptance evidence
   ↓
Activity start
   ↓
Scoped accepted work or unresolved effect
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `NotReleased, StaleAuthority or EvidenceUnverified` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ReleaseId, ActivityRevision, OperationId, EvidenceRef, ApprovedExtent` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** Archived integration scenario: Execution  /  NotRun. Ten units were planned, nine reported and seven accepted. Track them separately. Start requires release; losing reply after accepting seven resolves the original identity, not another seven. Isolated module check: Receive activity start for scoped trial edition R1 and a late completion observation for R0. Keep start R1 and no qualified completion at R1.
