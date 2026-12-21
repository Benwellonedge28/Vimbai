<!-- Remote work / remote work expense reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the remote work expense reference contract for Human Resources `remote_work`. Planned target `src/remote_work/remote_work_expense_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1491. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. For remote work expense reference, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
time observations, schedule edition and authorized approvals
   ↓
Remote work / remote work expense reference
   ↓
approved time input for Payroll and Costing
~~~

# Scalability

No semantic limit is imposed on eligible remote work expense reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TimeAmbiguous`, `ApprovalMissing`, `PeriodClosed`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: For remote work expense reference, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner. Denied or repeated input cannot create a second owner receipt.
