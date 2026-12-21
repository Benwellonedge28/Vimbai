# Ownership

This file owns the incident record contract for Human Resources `workplace_safety/incident`. Planned target `src/workplace_safety/incident/incident_record.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2112. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2112; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. Carry incident record as an explicit scoped element of the workplace safety / incident contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

Reconciliation rule: Maintain a supplied incident memorandum identifier, source edition and recorded review state independently; this record does not assess physical safety or any worker's medical state.

# Integration

```text
authorized safety and fitness references
   ↓
incident record
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible incident record inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `RestrictedEvidence`, `ReviewPending`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerRef`, `IncidentId`, `QualificationRef`, `Purpose`, `LimitedDecision`, `Expiry`, `AccessRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A fictional office administrative incident memorandum I1 revision 2 has review absent; read I1 revision 2 and review missing without determining fault or health status.

Apply [L](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
