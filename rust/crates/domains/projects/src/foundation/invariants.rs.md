<!-- Invariants; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/invariants.rs` responsibility in the pinned owning design. Keep separately versioned plan, accepted progress and authority references. Projects never acquires authority to post, pay or amend an external contract. The planned target `src/foundation/invariants.rs` is declared in its pinned owner design, line 557.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Keep separately versioned plan, accepted progress and authority references. Projects never acquires authority to post, pay or amend an external contract. Accept the applicable `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Authorized project/Book context and owner ports
   ↓
Invariants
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

**Proposed; NotRun.** Original suite case: Two distinct Books name a project Bridge. Reject cross-Book lookup and keep independent stable IDs. After losing a response to an accepted mutation, reconcile the original effect only. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Keep separately versioned plan, accepted progress and authority references.
