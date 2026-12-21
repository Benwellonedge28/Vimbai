# Ownership

This file owns the lib contract for Maintenance `src`. The planned target `src/lib.rs` appears in the [pinned master](../MAINTENANCE-DESIGN.md) at source line 318.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:318](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L318).

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Work marked complete does not clear inspection or release equipment. Distinguish reported activity, accepted repair and authorized return to service; no technical control procedures. For lib, carry src data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Maintenance root separates office furniture administrative work documentation, cost estimate and external review notes without inferring release or authority. Direct owner-local child contracts: `actuarial_integration/mod.rs.md`, `approvals/mod.rs.md`, `autonomous/mod.rs.md`, `availability/mod.rs.md`, `calibration/mod.rs.md`, `classifications/mod.rs.md`, `cleaning/mod.rs.md`, `commissioning/mod.rs.md`, `compliance/mod.rs.md`, `components/mod.rs.md`, `concurrency/mod.rs.md`, `condition/mod.rs.md`, `condition_based/mod.rs.md`, `configurations/mod.rs.md`, `consumables/mod.rs.md`, `context/mod.rs.md`, `contractors/mod.rs.md`, `controls/mod.rs.md`, `corrective/mod.rs.md`, `criticality/mod.rs.md`, `decommissioning/mod.rs.md`, `defects/mod.rs.md`, `deferred/mod.rs.md`, `diagnostics/mod.rs.md`, `distributed/mod.rs.md`, `downtime/mod.rs.md`, `emergency/mod.rs.md`, `equipment/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `execution/mod.rs.md`, `failures/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `functional_locations/mod.rs.md`, `inspections/mod.rs.md`, `integration/mod.rs.md`, `intelligence/mod.rs.md`, `interoperability/mod.rs.md`, `isolation/mod.rs.md`, `job_planning/mod.rs.md`, `lifecycle/mod.rs.md`, `lubrication/mod.rs.md`, `maintainability/mod.rs.md`, `maintainable_objects/mod.rs.md`, `maintenance_economics/mod.rs.md`, `maintenance_optimisation/mod.rs.md`, `maintenance_plans/mod.rs.md`, `maintenance_strategies/mod.rs.md`, `meters/mod.rs.md`, `metrics/mod.rs.md`, `migration/mod.rs.md`, `modifications/mod.rs.md`, `obsolescence/mod.rs.md`, `offline/mod.rs.md`, `opportunistic/mod.rs.md`, `overhauls/mod.rs.md`, `performance/mod.rs.md`, `permits/mod.rs.md`, `persistence/mod.rs.md`, `policies/mod.rs.md`, `predictive/mod.rs.md`, `preservation/mod.rs.md`, `preventive/mod.rs.md`, `privacy/mod.rs.md`, `proactive/mod.rs.md`, `profiles/mod.rs.md`, `projections/mod.rs.md`, `quality/mod.rs.md`, `queries/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `refurbishment/mod.rs.md`, `reliability/mod.rs.md`, `reliability_engineering/mod.rs.md`, `replacements/mod.rs.md`, `requests/mod.rs.md`, `resilience/mod.rs.md`, `resource_planning/mod.rs.md`, `return_to_service/mod.rs.md`, `risk_based/mod.rs.md`, `safety/mod.rs.md`, `scheduling/mod.rs.md`, `sector_profiles/mod.rs.md`, `security/mod.rs.md`, `service_agreements/mod.rs.md`, `shutdowns/mod.rs.md`, `spare_parts/mod.rs.md`, `sustainability/mod.rs.md`, `synchronisation/mod.rs.md`, `task_library/mod.rs.md`, `telemetry/mod.rs.md`, `testing/mod.rs.md`, `tools/mod.rs.md`, `turnarounds/mod.rs.md`, `verification/mod.rs.md`, `warranties/mod.rs.md`, `work_orders/mod.rs.md`, `workforce/mod.rs.md`.

# Integration

```text
verified maintenance records and documented business cutoffs
   ↓
lib
   ↓
maintenance review and qualified performance reporting
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InspectionUnverified`, `ReleasePending`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_order_id`, `asset_ref`, `reported_cutoff`, `state_kind`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M01](../MAINTENANCE-ACCEPTANCE-176.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Desk repair report says complete with estimate USD5 but no external review; render report status and estimate, not authorized release or recognized cost.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-ACCEPTANCE-176.md#m01`. This is design qualification only; execution and owner acceptance remain NotRun.
