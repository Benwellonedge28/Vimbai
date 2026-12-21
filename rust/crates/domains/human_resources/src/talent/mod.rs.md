# Ownership

This file owns the talent module surface contract for Human Resources `talent`. Planned target `src/talent/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1868. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 1868; planned design only, not implementation evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Expose these declared child interfaces: `critical_position_reference.rs`, `critical_skill_reference.rs`, `development_requirement.rs`, `internal_opportunity.rs`, `talent_pool.rs`, `talent_profile.rs`, `talent_requirement.rs`, `talent_retention_requirement.rs`, `talent_review.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Talent records are administrative reference metadata only; no automated consequential person assessment or selection. Direct owner-local children: talent_profile.rs, talent_requirement.rs, talent_pool.rs, internal_opportunity.rs, critical_skill_reference.rs, critical_position_reference.rs, development_requirement.rs, talent_review.rs, talent_retention_requirement.rs, verification.rs.

# Integration

```text
approved development plan and assessment evidence
   ↓
talent module surface
   ↓
human development and eligibility review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible talent module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `CredentialExpired`, `AssessmentUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two anonymized plan references cite distinct programme editions despite equal department labels; retain independent source metadata.

Apply [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
