# Ownership

This file owns the planned `src/progress/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Expose accepted and projected progress as distinct outputs; never imply payment, obligation fulfillment or posting from percentages.

Design-only at the pinned repository revision.

At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1557; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Expose accepted and projected progress as distinct outputs; never imply payment, obligation fulfillment or posting from percentages. Accept the applicable `ActivityId, MethodId, DenominatorRevision, UnitId, ObservationCut` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Reconciliation rule: Accepted evidence and projected progress use labelled versions of the same denominator and cannot silently substitute a forecast for acceptance. Explicit child contracts: `apportioned_effort.rs`, `effort_based_progress.rs`, `fifty_fifty_method.rs`, `level_of_effort.rs`, `milestone_based_progress.rs`, `progress_correction.rs`, `progress_evidence.rs`, `progress_measurement.rs`, `progress_method.rs`, `progress_observation.rs`, `progress_validation.rs`, `project_progress.rs`, `quantity_based_progress.rs`, `reconciliation.rs`, `units_completed.rs`, `weighted_progress.rs`, `work_package_progress.rs`, `zero_hundred_method.rs`.

# Integration

```text
Qualified accepted observations at coherent plan cut
   ↓
Projects progress/mod
   ↓
Verified progress or incomplete reported view
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `UnknownBasis, IncompatibleUnit or DuplicateCoverage` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ActivityId, MethodId, DenominatorRevision, UnitId, ObservationCut` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

File-specific acceptance (NotRun): Given activity total 10 units, projection 8 and accepted 6, display projected 80% and accepted 60% at denominator rev 1 without an invoice trigger.

Use [PRJ112-10](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-10) and focused positive/negative tests of the specific file rule: Expose accepted and projected progress as distinct outputs; never imply payment, obligation fulfillment or posting from percentages. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
