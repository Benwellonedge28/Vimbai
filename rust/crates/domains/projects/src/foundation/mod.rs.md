# Ownership

This file owns the planned `src/foundation/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Export only stable project types and owner ports; no process globals, consumer hardcoding or duplicate numeric systems.

Design-only at the pinned repository revision.

At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:548](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L548).

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Export only stable project types and owner ports; no process globals, consumer hardcoding or duplicate numeric systems. Accept the applicable `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

**File-specific invariant:** Expose immutable ordinary office-project record identity, Book scope and externally supplied review references via owner-local metadata only, no implicit provider or effects. Direct owner-local child contracts: `errors.rs.md`, `identifiers.rs.md`, `invariants.rs.md`, `operation.rs.md`, `outcomes.rs.md`, `portfolio.rs.md`, `ports/mod.rs.md`, `programme.rs.md`, `project.rs.md`, `revision.rs.md`, `validation.rs.md`.

# Integration

```text
Authorized project/Book context and owner ports
   ↓
Projects foundation/mod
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

Use [PRJ112-01](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01) and focused positive/negative tests of the specific file rule: Export only stable project types and owner ports; no process globals, consumer hardcoding or duplicate numeric systems. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** Two synthetic office projects share display title but distinct Book and project IDs. Reader retains both independently and no project mutation.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01`. This is design qualification only; execution and owner acceptance remain NotRun.
