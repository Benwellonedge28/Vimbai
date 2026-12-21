# Ownership

This file owns the workforce intelligence module surface contract for Human Resources `workforce_intelligence`. Planned target `src/workforce_intelligence/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2647. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2647](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2647).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `attendance_anomaly_signals.rs`, `certification_expiry_signals.rs`, `compensation_inconsistency_signals.rs`, `contract_expiry_signals.rs`, `excessive_overtime_signals.rs`, `feedback.rs`, `human_review_requirement.rs`, `intelligence_context.rs`, `leave_coverage_signals.rs`, `permit_expiry_signals.rs`, `recommendation_explanation.rs`, `recommendation_validation.rs`, `recruitment_delay_signals.rs`, `skill_gap_signals.rs`, `staffing_shortage_signals.rs`, `staffing_surplus_signals.rs`, `succession_gap_signals.rs`, `training_requirement_signals.rs`, `workforce_budget_signals.rs`, `workforce_cost_anomaly_signals.rs`, `working_time_conflict_signals.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** The workforce intelligence facade only exposes the exact owner-master children (intelligence_context, staffing_shortage_signals, staffing_surplus_signals, skill_gap_signals, certification_expiry_signals, training_requirement_signals, excessive_overtime_signals, working_time_conflict_signals, leave_coverage_signals, attendance_anomaly_signals, recruitment_delay_signals, succession_gap_signals, workforce_cost_anomaly_signals, workforce_budget_signals, contract_expiry_signals, permit_expiry_signals, compensation_inconsistency_signals, recommendation_explanation, recommendation_validation, human_review_requirement, feedback); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `attendance_anomaly_signals.rs.md`, `certification_expiry_signals.rs.md`, `compensation_inconsistency_signals.rs.md`, `contract_expiry_signals.rs.md`, `excessive_overtime_signals.rs.md`, `feedback.rs.md`, `human_review_requirement.rs.md`, `intelligence_context.rs.md`, `leave_coverage_signals.rs.md`, `permit_expiry_signals.rs.md`, `recommendation_explanation.rs.md`, `recommendation_validation.rs.md`, `recruitment_delay_signals.rs.md`, `skill_gap_signals.rs.md`, `staffing_shortage_signals.rs.md`, `staffing_surplus_signals.rs.md`, `succession_gap_signals.rs.md`, `training_requirement_signals.rs.md`, `workforce_budget_signals.rs.md`, `workforce_cost_anomaly_signals.rs.md`, `working_time_conflict_signals.rs.md`.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
workforce intelligence module surface
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workforce intelligence module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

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

**File-specific proposed acceptance (NotRun):** In an isolated workforce intelligence contract fixture, enumerate exactly 21 direct child contracts (intelligence_context, staffing_shortage_signals, staffing_surplus_signals, skill_gap_signals, certification_expiry_signals, training_requirement_signals, excessive_overtime_signals, working_time_conflict_signals, leave_coverage_signals, attendance_anomaly_signals, recruitment_delay_signals, succession_gap_signals, workforce_cost_anomaly_signals, workforce_budget_signals, contract_expiry_signals, permit_expiry_signals, compensation_inconsistency_signals, recommendation_explanation, recommendation_validation, human_review_requirement, feedback); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
