# Ownership

This file owns the remote work module surface contract for Human Resources `remote_work`. Planned target `src/remote_work/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 1484. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Expose these declared child interfaces: `arrangement_review.rs`, `cross_border_work_reference.rs`, `equipment_requirement.rs`, `hybrid_schedule.rs`, `remote_work_arrangement.rs`, `remote_work_expense_reference.rs`, `remote_work_policy.rs`, `remote_work_request.rs`, `verification.rs`, `workplace_eligibility.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Keep approved remote schedule, documented equipment and verified work facts separate; no surveillance or automatic payroll/state changes.

# Integration

```text
time observations, schedule edition and authorized approvals
   ↓
remote work module surface
   ↓
approved time input for Payroll and Costing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible remote work module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TimeAmbiguous`, `ApprovalMissing`, `PeriodClosed`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Plan authorized for Monday with equipment request pending. Show schedule authorized, readiness pending and work unconfirmed; no attendance or payroll record emitted.

Original acceptance context: Apply [D](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#d) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
