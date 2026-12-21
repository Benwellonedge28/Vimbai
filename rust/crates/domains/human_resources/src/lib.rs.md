# Ownership

This file owns the lib contract for Human Resources `src`. Planned target `src/lib.rs` appears in the [pinned master](../HUMAN-RESOURCES-DESIGN.md) at source line 335. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:335](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L335).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Carry lib as an explicit scoped element of the src contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

**File-specific invariant:** Expose exact owner-local workforce definition and aggregate report interface boundaries; import does not perform personnel action, payroll, individual measurement, monitoring or financial effects. Report only independently qualified aggregate records and preserve definition and completeness. Direct owner-local child contracts: `absence/mod.rs.md`, `accommodations/mod.rs.md`, `actuarial_integration/mod.rs.md`, `allowances/mod.rs.md`, `appointments/mod.rs.md`, `apprenticeships/mod.rs.md`, `approvals/mod.rs.md`, `assignments/mod.rs.md`, `attendance/mod.rs.md`, `benefits/mod.rs.md`, `candidates/mod.rs.md`, `career_development/mod.rs.md`, `certifications/mod.rs.md`, `classifications/mod.rs.md`, `collective_agreements/mod.rs.md`, `compatibility/mod.rs.md`, `compensation/mod.rs.md`, `competencies/mod.rs.md`, `compliance/mod.rs.md`, `concurrency/mod.rs.md`, `context/mod.rs.md`, `contractors/mod.rs.md`, `controls/mod.rs.md`, `disciplinary/mod.rs.md`, `distributed/mod.rs.md`, `employee_engagement/mod.rs.md`, `employee_expenses/mod.rs.md`, `employee_relations/mod.rs.md`, `employee_services/mod.rs.md`, `employment/mod.rs.md`, `employment_contracts/mod.rs.md`, `employment_lifecycle/mod.rs.md`, `employment_terms/mod.rs.md`, `equality/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `grades/mod.rs.md`, `grievances/mod.rs.md`, `holidays/mod.rs.md`, `incentives/mod.rs.md`, `industrial_relations/mod.rs.md`, `insurance_coordination/mod.rs.md`, `integration/mod.rs.md`, `international_employment/mod.rs.md`, `interoperability/mod.rs.md`, `investigations/mod.rs.md`, `job_architecture/mod.rs.md`, `jurisdiction_profiles/mod.rs.md`, `labour_costing/mod.rs.md`, `learning/mod.rs.md`, `leave/mod.rs.md`, `metrics/mod.rs.md`, `migration/mod.rs.md`, `mobility/mod.rs.md`, `occupational_health/mod.rs.md`, `offline/mod.rs.md`, `onboarding/mod.rs.md`, `overtime/mod.rs.md`, `payroll_coordination/mod.rs.md`, `pension_coordination/mod.rs.md`, `performance/mod.rs.md`, `performance_engineering/mod.rs.md`, `persistence/mod.rs.md`, `personnel/mod.rs.md`, `personnel_documents/mod.rs.md`, `policies/mod.rs.md`, `positions/mod.rs.md`, `post_employment/mod.rs.md`, `privacy/mod.rs.md`, `probation/mod.rs.md`, `profiles/mod.rs.md`, `projections/mod.rs.md`, `qualifications/mod.rs.md`, `queries/mod.rs.md`, `recognition/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `recruitment/mod.rs.md`, `remote_work/mod.rs.md`, `resilience/mod.rs.md`, `retirement/mod.rs.md`, `rostering/mod.rs.md`, `sector_profiles/mod.rs.md`, `security/mod.rs.md`, `selection/mod.rs.md`, `separation/mod.rs.md`, `shifts/mod.rs.md`, `skills/mod.rs.md`, `succession/mod.rs.md`, `sustainability/mod.rs.md`, `synchronisation/mod.rs.md`, `talent/mod.rs.md`, `timesheets/mod.rs.md`, `training/mod.rs.md`, `verification/mod.rs.md`, `volunteers/mod.rs.md`, `wellbeing/mod.rs.md`, `workforce/mod.rs.md`, `workforce_analytics/mod.rs.md`, `workforce_budgeting/mod.rs.md`, `workforce_economics/mod.rs.md`, `workforce_intelligence/mod.rs.md`, `workforce_planning/mod.rs.md`, `workforce_risk/mod.rs.md`, `working_time/mod.rs.md`, `workplace_safety/mod.rs.md`.

# Integration

```text
qualified identity and approved workforce records
   ↓
lib
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible lib inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [A](../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy aggregate workforce report has two declared definitions and only one independently qualified result. Root surfaces one report and one unresolved aggregate result without treating missing as zero, showing individual records, or triggering payroll or personnel changes.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
