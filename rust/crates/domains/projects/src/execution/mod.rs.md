# Ownership

This file owns the planned `src/execution/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate operational execution separately from runtime scheduling, Contracts obligations and accounting effects.

Design-only at the pinned repository revision.

At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:1532](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L1532).

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Coordinate operational execution separately from runtime scheduling, Contracts obligations and accounting effects. Accept the applicable `ReleaseId, ActivityRevision, OperationId, EvidenceRef, ApprovedExtent` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

**File-specific invariant:** Compose ordinary project request, externally reported work-status and independently supplied acceptance metadata without operational scheduling or physical activity. Direct owner-local child contracts: `activity_completion.rs.md`, `activity_pause.rs.md`, `activity_resume.rs.md`, `activity_start.rs.md`, `daily_work_record.rs.md`, `execution_authorisation.rs.md`, `execution_evidence.rs.md`, `execution_exception.rs.md`, `execution_plan.rs.md`, `operational_event.rs.md`, `reconciliation.rs.md`, `site_record.rs.md`, `work_package_execution.rs.md`, `work_release.rs.md`.

# Integration

```text
Authorized release, site facts and acceptance evidence
   ↓
Projects execution/mod
   ↓
Scoped accepted work or unresolved effect
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

Use [PRJ112-09](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-09) and focused positive/negative tests of the specific file rule: Coordinate operational execution separately from runtime scheduling, Contracts obligations and accounting effects. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** Office decoration report contains reported completed note and separate acceptance receipt missing. Reader returns both status categories without work execution or accounting decision.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-09`. This is design qualification only; execution and owner acceptance remain NotRun.
