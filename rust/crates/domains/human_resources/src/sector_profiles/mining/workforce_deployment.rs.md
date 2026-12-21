# Ownership

This file owns the workforce deployment contract for Human Resources `sector_profiles/mining`. Planned target `src/sector_profiles/mining/workforce_deployment.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2721. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2721](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2721).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Profiles are data about work and eligibility requirements. They neither perform hazardous controls nor grant authority, determine professional fitness, or set legal status. Keep a scoped credential and effective edition for qualification. Carry workforce deployment as an explicit scoped element of the sector profiles / mining contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

**File-specific invariant:** An aggregate administrative deployment plan cannot infer worker assignment, location or occupational eligibility.

# Integration

```text
versioned sector profile and approved workforce requirements
   ↓
workforce deployment
   ↓
scoped workforce configuration
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workforce deployment inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `UnknownProfile`, `QualificationMissing`, `ApplicabilityUnproven`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProfileId`, `Edition`, `RoleRef`, `Scope`, `QualificationRef`, `ApplicabilityStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [M](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy plan P2 has 3 planned positions and 0 verified allocation receipts; show capacity proposal only.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
