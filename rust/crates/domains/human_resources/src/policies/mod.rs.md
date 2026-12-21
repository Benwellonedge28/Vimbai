# Ownership

This file owns the policies module surface contract for Human Resources `policies`. Planned target `src/policies/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 515. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `attendance_policy.rs`, `benefits_policy.rs`, `compensation_policy.rs`, `disciplinary_policy.rs`, `employment_policy.rs`, `leave_policy.rs`, `performance_policy.rs`, `policy_applicability.rs`, `policy_definition.rs`, `policy_precedence.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_revision.rs`, `privacy_policy.rs`, `recruitment_policy.rs`, `separation_policy.rs`, `training_policy.rs`, `validation.rs`, `working_time_policy.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Policy module surfaces versioned administrative policy references without editing historic scoped approval references or executing administrative effects.

# Integration

```text
approved governance and original evidence
   ↓
policies module surface
   ↓
verification and qualified handoff owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible policies module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Store fictional approval Q1 tied to policy edition P1, publish P2, and assert Q1 retains P1 while no new approval is materialized.

Apply [Q](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
