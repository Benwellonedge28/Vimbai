# Ownership

This file owns the sector profiles module surface contract for Human Resources `sector_profiles`. Planned target `src/sector_profiles/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2703. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 2703; planned design only, not implementation evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Profiles are data about work and eligibility requirements. They neither perform hazardous controls nor grant authority, determine professional fitness, or set legal status. Keep a scoped credential and effective edition for qualification. Expose these declared child interfaces: `agriculture/`, `applicability.rs`, `banking/`, `education/`, `government/`, `healthcare/`, `hospitality/`, `household/`, `insurance/`, `manufacturing/`, `mining/`, `nonprofit/`, `profile_registry.rs`, `retail/`, `technology/`, `transport/`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: The facade carries role-catalogue profile references and review metadata, not worker-level qualification or hiring decisions. Industry label cannot replace independently reviewed scope. Exact direct children: profile_registry.rs, applicability.rs, verification.rs.

# Integration

```text
versioned sector profile and approved workforce requirements
   ↓
sector profiles module surface
   ↓
scoped workforce configuration
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible sector profiles module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `UnknownProfile`, `QualificationMissing`, `ApplicabilityUnproven`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProfileId`, `Edition`, `RoleRef`, `Scope`, `QualificationRef`, `ApplicabilityStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two administrative office-role descriptors use the same profile label but distinct profile versions; preserve both references and never infer worker eligibility.

Apply [M](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
