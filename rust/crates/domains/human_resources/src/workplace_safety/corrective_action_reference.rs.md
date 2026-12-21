# Ownership

This file owns the corrective action reference contract for Human Resources `workplace_safety`. Planned target `src/workplace_safety/corrective_action_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2120. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2120; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. Corrective action reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

Reconciliation rule: A corrective-action memorandum reference retains issuer-independent record ID and edition separately from a supplied completion reference or reviewed result.

# Integration

```text
authorized safety and fitness references
   ↓
corrective action reference
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible corrective action reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `RestrictedEvidence`, `ReviewPending`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerRef`, `IncidentId`, `QualificationRef`, `Purpose`, `LimitedDecision`, `Expiry`, `AccessRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A mock office incident memorandum links administrative action document A2 with no completion record; return A2 and completion unset.

Apply [L](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
