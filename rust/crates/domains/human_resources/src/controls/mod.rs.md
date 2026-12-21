# Ownership

This file owns the controls module surface contract for Human Resources `controls`. Planned target `src/controls/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2787. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `appointment_authority_control.rs`, `attendance_integrity_control.rs`, `benefit_eligibility_control.rs`, `compensation_authority_control.rs`, `confidentiality_control.rs`, `control_definition.rs`, `employment_change_control.rs`, `employment_identity_control.rs`, `leave_entitlement_control.rs`, `position_occupancy_control.rs`, `qualification_control.rs`, `segregation_of_duties.rs`, `separation_control.rs`, `verification.rs`, `working_time_control.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Expose control definition, review outcome and unresolved evidence as distinct states.

# Integration

```text
approved governance and original evidence
   ↓
controls module surface
   ↓
verification and qualified handoff owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible controls module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Control C1 has passed review, C2 has no outcome; facade reports one passed and one unresolved.

Apply [Q](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
