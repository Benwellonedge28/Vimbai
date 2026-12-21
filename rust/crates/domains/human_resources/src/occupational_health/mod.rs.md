# Ownership

This file owns the occupational health module surface contract for Human Resources `occupational_health`. Planned target `src/occupational_health/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2131. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2131](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2131).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. Expose these declared child interfaces: `confidential_health_reference.rs`, `fitness_for_work_reference.rs`, `health_surveillance_requirement.rs`, `medical_clearance_reference.rs`, `medical_review_requirement.rs`, `occupational_exposure_reference.rs`, `occupational_health_requirement.rs`, `return_to_work_reference.rs`, `verification.rs`, `work_restriction_reference.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** The occupational health facade only exposes the exact owner-master children (occupational_health_requirement, fitness_for_work_reference, medical_clearance_reference, occupational_exposure_reference, health_surveillance_requirement, work_restriction_reference, medical_review_requirement, return_to_work_reference, confidential_health_reference, verification); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `confidential_health_reference.rs.md`, `fitness_for_work_reference.rs.md`, `health_surveillance_requirement.rs.md`, `medical_clearance_reference.rs.md`, `medical_review_requirement.rs.md`, `occupational_exposure_reference.rs.md`, `occupational_health_requirement.rs.md`, `return_to_work_reference.rs.md`, `verification.rs.md`, `work_restriction_reference.rs.md`.

# Integration

```text
authorized safety and fitness references
   ↓
occupational health module surface
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible occupational health module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `RestrictedEvidence`, `ReviewPending`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerRef`, `IncidentId`, `QualificationRef`, `Purpose`, `LimitedDecision`, `Expiry`, `AccessRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [L](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated occupational health contract fixture, enumerate exactly 10 direct child contracts (occupational_health_requirement, fitness_for_work_reference, medical_clearance_reference, occupational_exposure_reference, health_surveillance_requirement, work_restriction_reference, medical_review_requirement, return_to_work_reference, confidential_health_reference, verification); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
