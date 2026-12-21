# Ownership

This file owns the planned `src/foundation/ports/mod.rs` responsibility in the [Projects design](../../../PROJECTS-DESIGN.md). Define owner-consumed reference ports separately from provider routing; normalize capabilities explicitly.

Design-only at the pinned repository revision.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:560](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L560).

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Define owner-consumed reference ports separately from provider routing; normalize capabilities explicitly. Accept the applicable `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

**File-specific invariant:** Compose ordinary project administrative request/document/reference ports independently of provider routing, approval and actual effects. Direct owner-local child contracts: `authority.rs.md`, `command.rs.md`, `query.rs.md`, `repository.rs.md`.

# Integration

```text
Authorized project/Book context and owner ports
   ↓
Projects foundation/ports/mod
   ↓
Qualified project command/read result
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

Use [PRJ112-01](../../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01) and focused positive/negative tests of the specific file rule: Define owner-consumed reference ports separately from provider routing; normalize capabilities explicitly. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** Facade returns source project metadata, proposed request Q and missing owner outcome. No new permission, project write or external call.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01`. This is design qualification only; execution and owner acceptance remain NotRun.
