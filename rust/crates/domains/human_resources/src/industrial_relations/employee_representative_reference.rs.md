<!-- Employee Representative Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the employee representative reference contract for Human Resources `industrial_relations`. Planned target `src/industrial_relations/employee_representative_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1991. No Rust crate exists here at this pin. The pinned owner design declares `src/industrial_relations/employee_representative_reference.rs` at line 1991.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Allegation, evidence, response, decision and appeal are different states. No automated adverse employment decision. Restrict sensitive data by purpose and current membership; unverified signal is never a finding. Employee representative reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
authorized case records and human-reviewed decisions
   ↓
Employee Representative Reference evidence boundary
   ↓
scoped case workers and independent appeal review
~~~

# Scalability

No semantic limit is imposed on eligible employee representative reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceUnverified`, `ReviewerIneligible`, `DisclosureDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `WorkerScope`, `PolicyEdition`, `AllegationRef`, `EvidenceRef`, `ReviewRef`, `DisclosurePurpose`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** An allegation is filed and an independent review is pending; the worker's status and pay remain unchanged. An unauthorized manager cannot retrieve the case title or facts. At the employee representative reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Employee representative reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Compare source result, not an inferred write.
