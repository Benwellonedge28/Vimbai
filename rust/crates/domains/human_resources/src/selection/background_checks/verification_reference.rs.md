<!-- Verification Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification reference contract for Human Resources `selection/background_checks`. Planned target `src/selection/background_checks/verification_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 978. No Rust crate exists here at this pin. The pinned owner design declares `src/selection/background_checks/verification_reference.rs` at line 978.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep submitted application, selection review, authorized offer, offer acceptance and actual employment start separate. Treat background checks and references as scoped verified evidence only. No automated hiring, ranking for adverse selection, external outreach or access grants. Verification reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
authorized candidate records and explicitly approved decisions
   ↓
Verification Reference evidence boundary
   ↓
reviewed offers and employment intake
~~~

# Scalability

No semantic limit is imposed on eligible verification reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SelectionUnreviewed`, `ConsentMissing`, `StartUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CandidateId`, `ApplicationId`, `Scope`, `DecisionRef`, `EffectiveStart`, `ConsentOrPolicyRef`, `SourceRevision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references. At the verification reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Verification reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Compare source result, not an inferred write.
