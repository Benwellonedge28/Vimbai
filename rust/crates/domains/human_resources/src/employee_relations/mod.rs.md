# Ownership

This file owns the employee relations module surface contract for Human Resources `employee_relations`. Planned target `src/employee_relations/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1973. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Allegation, evidence, response, decision and appeal are different states. No automated adverse employment decision. Restrict sensitive data by purpose and current membership; unverified signal is never a finding. Expose these declared child interfaces: `case_identity.rs`, `case_revision.rs`, `employee_consultation.rs`, `employee_relation_case.rs`, `follow_up_requirement.rs`, `mediation_reference.rs`, `resolution_evidence.rs`, `resolution_requirement.rs`, `verification.rs`, `workplace_concern.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Compose scoped concern, consultation, response and resolution records without translating allegations into employment changes.

# Integration

```text
authorized case records and human-reviewed decisions
   ↓
employee relations module surface
   ↓
scoped case workers and independent appeal review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employee relations module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceUnverified`, `ReviewerIneligible`, `DisclosureDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `WorkerScope`, `PolicyEdition`, `AllegationRef`, `EvidenceRef`, `ReviewRef`, `DisclosurePurpose`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Concern C is reported and consultation held, but resolution absent; status remains unresolved and pay unchanged.

Apply [K](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#k) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
