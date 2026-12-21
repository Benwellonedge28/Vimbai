# Ownership

This file owns the verification module surface contract for Human Resources `verification`. Planned target `src/verification/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 4164. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `assignment_verification.rs`, `attendance_verification.rs`, `benefits_verification.rs`, `compensation_verification.rs`, `employment_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `leave_verification.rs`, `migration_verification.rs`, `payroll_evidence_verification.rs`, `personnel_verification.rs`, `recovery_verification.rs`, `separation_verification.rs`, `working_time_verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Verification exposes the scoped evidence results from its child contracts and never treats matching totals as proof matching assignments.

# Integration

```text
approved governance and original evidence
   ↓
verification module surface
   ↓
verification and qualified handoff owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible verification module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Prepare approved record for fictional A1 with 7 hours and unapproved A2 with 7; verification shows A1 evidenced and A2 unresolved despite equal quantities.

Apply [Q](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
