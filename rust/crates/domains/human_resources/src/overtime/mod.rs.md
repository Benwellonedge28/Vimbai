# Ownership

This file owns the overtime module surface contract for Human Resources `overtime`. Planned target `src/overtime/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1301. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Expose these declared child interfaces: `compensatory_time_reference.rs`, `overtime_approval.rs`, `overtime_classification.rs`, `overtime_eligibility.rs`, `overtime_limit_validation.rs`, `overtime_quantity.rs`, `overtime_request.rs`, `overtime_requirement.rs`, `overtime_worked.rs`, `payroll_evidence.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
time observations, schedule edition and authorized approvals
   ↓
overtime module surface
   ↓
approved time input for Payroll and Costing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible overtime module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TimeAmbiguous`, `ApprovalMissing`, `PeriodClosed`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [D](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#d) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1301) declares this planned module, not an active implementation. Extend [D](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#d) using isolated synthetic fixtures only.

One approved post-cutoff hour becomes a distinct correction to seven previously approved. Same correction ID replays once and does not rewrite either record.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
