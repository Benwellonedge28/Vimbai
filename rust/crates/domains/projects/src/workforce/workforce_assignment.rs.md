<!-- Workforce Assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/workforce/workforce_assignment.rs` responsibility in the pinned owning design. Require active eligible worker capacity and authorized interval at confirmation; planned assignment doesn't constitute worked time. The planned target `src/workforce/workforce_assignment.rs` is declared in its pinned owner design, line 1246.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Require active eligible worker capacity and authorized interval at confirmation; planned assignment doesn't constitute worked time. Require exact Project/Book scope and applicable `WorkerRef, AssignmentId, TimeEntryRevision, ApprovedHours, PayrollRef`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Accepted workforce assignment and qualified observed hours
   ↓
Workforce Assignment
   ↓
Qualified operational evidence or correction candidate
~~~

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

**Proposed; NotRun.** Original suite case: Approve 24 hours, then accept a correction to 26 at next revision. Preserve original 24-hour evidence and route the +2 hours with stable original references, without rewriting Payroll or asserting either amount was paid. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Require active eligible worker capacity and authorized interval at confirmation; planned assignment doesn't constitute worked time.
