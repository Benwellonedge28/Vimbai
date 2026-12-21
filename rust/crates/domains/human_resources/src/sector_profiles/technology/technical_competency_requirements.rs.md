# Ownership

This file owns the technical competency requirements contract for Human Resources `sector_profiles/technology`. Planned target `src/sector_profiles/technology/technical_competency_requirements.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2742. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2742; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Profiles are data about work and eligibility requirements. They neither perform hazardous controls nor grant authority, determine professional fitness, or set legal status. Keep a scoped credential and effective edition for qualification. Carry technical competency requirements as an explicit scoped element of the sector profiles / technology contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

Reconciliation rule: Keep clerical technology-course requirement references and editions separate from independently supplied course completion records; no occupational clearance inferred.

# Integration

```text
versioned sector profile and approved workforce requirements
   ↓
technical competency requirements
   ↓
scoped workforce configuration
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible technical competency requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `UnknownProfile`, `QualificationMissing`, `ApplicabilityUnproven`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProfileId`, `Edition`, `RoleRef`, `Scope`, `QualificationRef`, `ApplicabilityStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A mock office spreadsheet training plan references course T2 and no completion record; display T2 as requirement, not proof a worker is qualified.

Apply [M](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
