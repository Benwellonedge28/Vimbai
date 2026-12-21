# Ownership

This file owns the planned `src/changes/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate propose, assess, approve, apply and reconcile under stable identity with no direct ledger writes.

Design-only at the pinned repository revision.

At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.

Exact owner placement: `src/changes/mod.rs`, pinned master line 1724.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Coordinate propose, assess, approve, apply and reconcile under stable identity with no direct ledger writes. Accept the applicable `ChangeId, BaseRevision, ImpactCut, ProposedRevision, ApprovalRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Retain approved and draft changes independently against exact baseline reference.

# Integration

```text
Candidate change with cross-owner impacts
   ↓
Projects changes/mod
   ↓
Staged change or verified authorized apply
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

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

File-specific proposed acceptance (NotRun): Draft revision shifts three milestones; original still shows authorized dates. New schedule is viewable draft only.

Original acceptance context: Use [PRJ112-11](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-11) and focused positive/negative tests of the specific file rule: Coordinate propose, assess, approve, apply and reconcile under stable identity with no direct ledger writes. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
