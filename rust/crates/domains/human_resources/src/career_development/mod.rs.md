# Ownership

This file owns the career development module surface contract for Human Resources `career_development`. Planned target `src/career_development/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1929. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1929; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Expose these declared child interfaces: `career_path.rs`, `career_preference.rs`, `career_profile.rs`, `coaching/`, `development_plan.rs`, `development_progress.rs`, `mentoring/`, `progression_requirement.rs`, `promotion_readiness.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: The development facade exposes learning progress and independently observed qualification metadata as different record kinds; a completed learning record cannot substitute a pending credential observation or alter a role. Exact direct child contracts: `career_path.rs`, `career_preference.rs`, `career_profile.rs`, `development_plan.rs`, `development_progress.rs`, `progression_requirement.rs`, `promotion_readiness.rs`, `verification.rs`. Direct child contracts: `career_path.rs`, `career_preference.rs`, `career_profile.rs`, `development_plan.rs`, `development_progress.rs`, `progression_requirement.rs`, `promotion_readiness.rs`, `verification.rs`.

# Integration

```text
approved development plan and assessment evidence
   ↓
career development module surface
   ↓
human development and eligibility review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible career development module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `CredentialExpired`, `AssessmentUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic learner L has course completion record C and credential evidence unavailable; return completion recorded and credential unknown, preserve both when a second verified credential descriptor later appears, and assert no personnel or role mutation.

Apply [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
