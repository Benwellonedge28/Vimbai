# Ownership

This file owns the approvals module surface contract for Human Resources `approvals`. Planned target `src/approvals/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2809. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `appointment_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `attendance_correction_approval.rs`, `benefit_enrolment_approval.rs`, `compensation_change_approval.rs`, `disciplinary_approval.rs`, `employment_change_approval.rs`, `leave_approval.rs`, `overtime_approval.rs`, `promotion_approval.rs`, `recruitment_approval.rs`, `separation_approval.rs`, `transfer_approval.rs`, `validation.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Approval module surfaces the original administrative request reference and the referred revision without substituting another request that has an identical aggregate.

# Integration

```text
approved governance and original evidence
   ↓
approvals module surface
   ↓
verification and qualified handoff owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible approvals module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic approval of timesheet correction T1 on A1 contains 2 hours; T2 on A2 also has 2 hours. T2 remains unapproved and no payroll output appears.

Apply [Q](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
