<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `appointment_evidence.rs`, `attendance_evidence.rs`, `benefit_evidence.rs`, `compensation_evidence.rs`, `contract_evidence.rs`, `disciplinary_evidence.rs`, `employment_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `leave_evidence.rs`, `performance_evidence.rs`, `provenance.rs`, `qualification_evidence.rs`, `separation_evidence.rs`, `verification.rs`, `working_time_evidence.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2835.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `appointment_evidence.rs`, `attendance_evidence.rs`, `benefit_evidence.rs`, `compensation_evidence.rs`, `contract_evidence.rs`, `disciplinary_evidence.rs`, `employment_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `leave_evidence.rs`, `performance_evidence.rs`, `provenance.rs`, `qualification_evidence.rs`, `separation_evidence.rs`, `verification.rs`, `working_time_evidence.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `appointment_evidence.rs`, `attendance_evidence.rs`, `benefit_evidence.rs`, `compensation_evidence.rs`, `contract_evidence.rs`, `disciplinary_evidence.rs`, `employment_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `leave_evidence.rs`, `performance_evidence.rs`, `provenance.rs`, `qualification_evidence.rs`, `separation_evidence.rs`, `verification.rs`, `working_time_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved governance and original evidence
   ↓
Src Evidence module boundary
   ↓
verification and qualified handoff owners
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation. In a synthetic composition fixture, import each previously qualified child (`appointment_evidence.rs`, `attendance_evidence.rs`, `benefit_evidence.rs`, `compensation_evidence.rs`, `contract_evidence.rs`, `disciplinary_evidence.rs`, `employment_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `leave_evidence.rs`, `performance_evidence.rs`, `provenance.rs`, `qualification_evidence.rs`, `separation_evidence.rs`, `verification.rs`, `working_time_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
