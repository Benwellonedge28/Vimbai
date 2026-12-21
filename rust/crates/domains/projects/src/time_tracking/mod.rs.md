# Ownership

This file owns the planned `src/time_tracking/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Separate submitted, approved, corrected and financially applied hours, preserving historical evidence.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1349; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Separate submitted, approved, corrected and financially applied hours, preserving historical evidence. Require exact Project/Book scope and applicable `WorkerRef, AssignmentId, TimeEntryRevision, ApprovedHours, PayrollRef`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Time evidence distinguishes originally approved hours and later correction, with separately observed payroll application references. Explicit child contracts: `activity_time.rs`, `billable_time.rs`, `costing_reference.rs`, `nonbillable_time.rs`, `overtime_reference.rs`, `payroll_reference.rs`, `reconciliation.rs`, `time_entry.rs`, `time_entry_approval.rs`, `time_entry_correction.rs`, `time_entry_evidence.rs`, `timesheet.rs`.

# Integration

```text
Accepted workforce assignment and qualified observed hours
   ↓
Projects time_tracking/mod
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

File-specific acceptance (NotRun): Given approved 24 hours and correction to 26 pending payroll application, display 24 approved original, +2 correction and no new payroll receipt.

Run [PRJ113-09](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-09) plus focused positive and refusal tests for the module rule: Separate submitted, approved, corrected and financially applied hours, preserving historical evidence. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
