# Ownership

This file owns the workplace safety module surface contract for Human Resources `workplace_safety`. Planned target `src/workplace_safety/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2105. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2105](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2105).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. Expose these declared child interfaces: `accident/`, `corrective_action_reference.rs`, `employee_exposure_reference.rs`, `incident/`, `protective_equipment_reference.rs`, `return_to_work_requirement.rs`, `safety_requirement.rs`, `safety_training_reference.rs`, `verification.rs`, `workplace_hazard_reference.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** Catalogue the exact 10 direct owner-local companions from the declared workplace_safety tree. Human-reviewed administrative references alone do not establish employment, health, suitability or operational outcomes. No autonomous scoring, adverse decisions, screening, live surveillance or notifications follow module import. Direct owner-local child contracts: `accident/mod.rs.md`, `corrective_action_reference.rs.md`, `employee_exposure_reference.rs.md`, `incident/mod.rs.md`, `protective_equipment_reference.rs.md`, `return_to_work_requirement.rs.md`, `safety_requirement.rs.md`, `safety_training_reference.rs.md`, `verification.rs.md`, `workplace_hazard_reference.rs.md`.

# Integration

```text
authorized safety and fitness references
   ↓
workplace safety module surface
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workplace safety module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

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

**File-specific proposed acceptance (NotRun):** Inspect synthetic workplace_safety catalogue with 10 direct entries; swap a named child for another duplicate and reject complete status despite equal count. No personnel records or effects.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
