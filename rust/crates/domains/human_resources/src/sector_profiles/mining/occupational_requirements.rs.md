# Ownership

This file owns the occupational requirements contract for Human Resources `sector_profiles/mining`. Planned target `src/sector_profiles/mining/occupational_requirements.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2720. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 2720; planned design only, not implementation evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Profiles are data about work and eligibility requirements. They neither perform hazardous controls nor grant authority, determine professional fitness, or set legal status. Keep a scoped credential and effective edition for qualification. Carry occupational requirements as an explicit scoped element of the sector profiles / mining contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

Reconciliation rule: Retain site-level requirement catalogue IDs and effective editions as inert descriptors, never issue directions or assign a worker.

# Integration

```text
versioned sector profile and approved workforce requirements
   ↓
occupational requirements
   ↓
scoped workforce configuration
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible occupational requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `UnknownProfile`, `QualificationMissing`, `ApplicabilityUnproven`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProfileId`, `Edition`, `RoleRef`, `Scope`, `QualificationRef`, `ApplicabilityStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A fictional site catalogue references edition A and a later supplied requirement edition B; preserve historic scope and report overlap for review.

Apply [M](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
