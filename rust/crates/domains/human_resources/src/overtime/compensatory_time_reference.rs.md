<!-- Compensatory Time Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensatory time reference contract for Human Resources `overtime`. Planned target `src/overtime/compensatory_time_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1309. No Rust crate exists here at this pin. The pinned owner design declares `src/overtime/compensatory_time_reference.rs` at line 1309.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Compensatory time reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
time observations, schedule edition and authorized approvals
   ↓
Compensatory Time Reference
   ↓
approved time input for Payroll and Costing
~~~

# Scalability

No semantic limit is imposed on eligible compensatory time reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TimeAmbiguous`, `ApprovalMissing`, `PeriodClosed`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A worker scheduled for 8 hours records 7 approved hours. Payroll gets 7. If a later independently approved correction adds 1 hour after cutoff, it creates a separate adjustment request, not an edited payroll run. In the compensatory time reference projection verify: Schedule, actual capture, review and approved time are separate. No owner state changes when inspecting the result.
