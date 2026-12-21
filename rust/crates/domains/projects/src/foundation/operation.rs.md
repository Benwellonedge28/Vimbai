<!-- Operation; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/operation.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Bind effect class, exact project scope and original operation ID before durable state. Reject diverging replay. Design-only at the pinned repository revision. The pinned owner design declares `src/foundation/operation.rs` at line 554.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Canonical operation identity couples exact scope, applied revision and pending state separately from receipt identity. Bind effect class, exact project scope and original operation ID before durable state. Reject diverging replay. Accept the applicable `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Authorized project/Book context and owner ports
   ↓
Operation
   ↓
Qualified project command/read result
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `ScopeMismatch, RevisionConflict or UnknownOutcome` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** Archived integration scenario: Foundation  /  NotRun. Two distinct Books name a project Bridge. Reject cross-Book lookup and keep independent stable IDs. After losing a response to an accepted mutation, reconcile the original effect only. Isolated module check: Two synthetic requests share amount and display label but distinct operation IDs; replay one and observe exactly one qualified effect for the replayed ID while retaining distinct pending status for the other.
