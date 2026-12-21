# Ownership

This file owns the planned `src/initiation/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate request, candidate charter, approval and registry addition; no independent legal or financial authority.

Design-only at the pinned repository revision.

At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 713; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Coordinate request, candidate charter, approval and registry addition; no independent legal or financial authority. Accept the applicable `ProposalId, CharterRevision, SponsorRef, DecisionRef, ScopeKey` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Reconciliation rule: The candidate charter and registered project revision are separate objects; reuse the original proposal identity when observing an unresolved registration. Explicit child contracts: `authorisation_reference.rs`, `initiation_decision.rs`, `opportunity_statement.rs`, `preliminary_cost_reference.rs`, `preliminary_requirements.rs`, `preliminary_resource_estimate.rs`, `preliminary_scope.rs`, `problem_statement.rs`, `project_charter.rs`, `project_proposal.rs`, `project_purpose.rs`, `project_request.rs`, `project_sponsor.rs`, `registration.rs`, `strategic_alignment.rs`.

# Integration

```text
Approved charter inputs and authorized sponsor decision
   ↓
Projects initiation/mod
   ↓
Proposed or registered project state
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `MissingSponsor, StaleDecision or CharterIncomplete` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProposalId, CharterRevision, SponsorRef, DecisionRef, ScopeKey` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

File-specific acceptance (NotRun): Given P1 draft charter rev 2 and no registry confirmation, show charter rev 2 as draft and project registration unknown, with no second proposal.

Use [PRJ112-02](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-02) and focused positive/negative tests of the specific file rule: Coordinate request, candidate charter, approval and registry addition; no independent legal or financial authority. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
