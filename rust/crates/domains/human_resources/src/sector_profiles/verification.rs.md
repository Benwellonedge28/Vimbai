# Ownership

This file owns the verification contract for Human Resources `sector_profiles`. Planned target `src/sector_profiles/verification.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2745. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Profiles are data about work and eligibility requirements. They neither perform hazardous controls nor grant authority, determine professional fitness, or set legal status. Keep a scoped credential and effective edition for qualification. Verification retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

```text
versioned sector profile and approved workforce requirements
   ↓
verification
   ↓
scoped workforce configuration
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `UnknownProfile`, `QualificationMissing`, `ApplicabilityUnproven`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProfileId`, `Edition`, `RoleRef`, `Scope`, `QualificationRef`, `ApplicabilityStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [M](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2745) declares this planned module, not an active implementation. Extend [M](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#m) using isolated synthetic fixtures only.

Profile edition v2 adds a credential; keep historic v1 interpretation. A new v2 enrollment without qualified evidence needs review rather than active qualification.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
