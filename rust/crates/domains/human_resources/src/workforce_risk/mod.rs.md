# Ownership

This file owns the workforce risk module surface contract for Human Resources `workforce_risk`. Planned target `src/workforce_risk/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2574. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2574](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2574).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `absenteeism_exposure.rs`, `certification_expiry_exposure.rs`, `critical_position_exposure.rs`, `employment_compliance_exposure.rs`, `occupational_exposure_reference.rs`, `risk_assessment_reference.rs`, `skill_concentration_exposure.rs`, `succession_gap_exposure.rs`, `turnover_exposure.rs`, `verification.rs`, `workforce_capacity_exposure.rs`, `workforce_continuity_requirement.rs`, `workforce_risk_context.rs`, `working_time_exposure.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** The workforce risk facade only exposes the exact owner-master children (workforce_risk_context, critical_position_exposure, skill_concentration_exposure, succession_gap_exposure, workforce_capacity_exposure, turnover_exposure, absenteeism_exposure, certification_expiry_exposure, working_time_exposure, occupational_exposure_reference, employment_compliance_exposure, workforce_continuity_requirement, risk_assessment_reference, verification); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `absenteeism_exposure.rs.md`, `certification_expiry_exposure.rs.md`, `critical_position_exposure.rs.md`, `employment_compliance_exposure.rs.md`, `occupational_exposure_reference.rs.md`, `risk_assessment_reference.rs.md`, `skill_concentration_exposure.rs.md`, `succession_gap_exposure.rs.md`, `turnover_exposure.rs.md`, `verification.rs.md`, `workforce_capacity_exposure.rs.md`, `workforce_continuity_requirement.rs.md`, `workforce_risk_context.rs.md`, `working_time_exposure.rs.md`.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
workforce risk module surface
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workforce risk module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [P](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated workforce risk contract fixture, enumerate exactly 14 direct child contracts (workforce_risk_context, critical_position_exposure, skill_concentration_exposure, succession_gap_exposure, workforce_capacity_exposure, turnover_exposure, absenteeism_exposure, certification_expiry_exposure, working_time_exposure, occupational_exposure_reference, employment_compliance_exposure, workforce_continuity_requirement, risk_assessment_reference, verification); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
