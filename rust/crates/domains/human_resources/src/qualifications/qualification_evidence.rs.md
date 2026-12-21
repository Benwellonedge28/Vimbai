# Ownership

This file owns the qualification evidence contract for Human Resources `qualifications`. Planned target `src/qualifications/qualification_evidence.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 1782. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Qualification evidence retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

Separate supplied file identity and accepted verification evidence, retaining exact issuer, scope and date.

# Integration

```text
approved development plan and assessment evidence
   ↓
qualification evidence
   ↓
human development and eligibility review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible qualification evidence inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `CredentialExpired`, `AssessmentUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A record references certificate E1 with exact qualification Q1. Verified Q2 sharing issuer and dates cannot qualify Q1; submitted Q1 evidence remains attached as submitted.

Original acceptance context: Apply [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
