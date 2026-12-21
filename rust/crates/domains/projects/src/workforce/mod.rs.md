# Ownership

This file owns the planned `src/workforce/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate project team and work evidence without owning HR records, external contracts, credentials or payroll.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1236; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate project team and work evidence without owning HR records, external contracts, credentials or payroll. Require exact Project/Book scope and applicable `WorkerRef, AssignmentId, TimeEntryRevision, ApprovedHours, PayrollRef`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Workforce assignment records keep worker identity reference, planned allocation and owner-reported time separate from any payroll record. Explicit child contracts: `certification_reference.rs`, `competency_reference.rs`, `contractor_reference.rs`, `labour_cost_reference.rs`, `labour_effort.rs`, `project_team.rs`, `reconciliation.rs`, `role_requirement.rs`, `shift_requirement.rs`, `skill_requirement.rs`, `team_membership.rs`, `worker_reference.rs`, `workforce_assignment.rs`, `workforce_availability.rs`, `workforce_conflict.rs`.

# Integration

```text
Accepted workforce assignment and qualified observed hours
   ↓
Projects workforce/mod
   ↓
Qualified operational evidence or correction candidate
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `OverlappingTime, StaleApproval or PendingPayroll`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `WorkerRef, AssignmentId, TimeEntryRevision, ApprovedHours, PayrollRef` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific acceptance (NotRun): Given W assigned 10 hours and approved time 8, project view shows 10 planned and 8 approved with payroll reference absent.

Run [PRJ113-09](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-09) plus focused positive and refusal tests for the module rule: Coordinate project team and work evidence without owning HR records, external contracts, credentials or payroll. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
