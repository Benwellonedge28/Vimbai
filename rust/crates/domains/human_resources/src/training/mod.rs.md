# Ownership

This file owns the training module surface contract for Human Resources `training`. Planned target `src/training/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1836. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1836; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Expose these declared child interfaces: `mandatory_training/`, `professional_development/`, `training_assessment.rs`, `training_attendance.rs`, `training_budget_reference.rs`, `training_completion.rs`, `training_cost_reference.rs`, `training_effectiveness.rs`, `training_programme.rs`, `training_provider_reference.rs`, `training_registration.rs`, `training_requirement.rs`, `training_session.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Training session attendance and completion descriptors are separate from a credential observation and from programme requirements; import does not perform any workforce effect. Exact direct child contracts: `training_assessment.rs`, `training_attendance.rs`, `training_budget_reference.rs`, `training_completion.rs`, `training_cost_reference.rs`, `training_effectiveness.rs`, `training_programme.rs`, `training_provider_reference.rs`, `training_registration.rs`, `training_requirement.rs`, `training_session.rs`, `verification.rs`. Direct child contracts: `training_assessment.rs`, `training_attendance.rs`, `training_budget_reference.rs`, `training_completion.rs`, `training_cost_reference.rs`, `training_effectiveness.rs`, `training_programme.rs`, `training_provider_reference.rs`, `training_registration.rs`, `training_requirement.rs`, `training_session.rs`, `verification.rs`.

# Integration

```text
approved development plan and assessment evidence
   ↓
training module surface
   ↓
human development and eligibility review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible training module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `CredentialExpired`, `AssessmentUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For synthetic programme P and session S record attendance true but completion absent; return attendance recorded and completion unknown, then a separately supplied completion record remains distinct from qualification. No workforce record changes.

Apply [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
