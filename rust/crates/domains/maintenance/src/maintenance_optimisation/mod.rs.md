# Ownership

This file owns maintenance optimisation public boundary in the Maintenance `maintenance_optimisation` namespace. It is the implementation contract for planned `src/maintenance_optimisation/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:2128](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L2128).

# Does not own

This file does not own operational commands, mandatory constraint policy or generic optimizers. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `budget_reference.rs`, `maintenance_interval_proposal.rs`, `objective_definition.rs`, `optimisation_context.rs`, `recommendation.rs`, `regulatory_constraints.rs`, `reliability_constraints.rs`, `replacement_timing_proposal.rs`, `resource_constraints.rs`, `safety_constraints.rs`, `scenario_reference.rs`, `sensitivity_reference.rs`, `shutdown_window_proposal.rs`, `spare_part_requirement_proposal.rs`, `verification.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

**File-specific invariant:** Compose ordinary office furniture administrative scheduling proposals, reviewed document constraint references and reported assessments without optimization or equipment actions. Direct owner-local child contracts: `budget_reference.rs.md`, `maintenance_interval_proposal.rs.md`, `objective_definition.rs.md`, `optimisation_context.rs.md`, `recommendation.rs.md`, `regulatory_constraints.rs.md`, `reliability_constraints.rs.md`, `replacement_timing_proposal.rs.md`, `resource_constraints.rs.md`, `safety_constraints.rs.md`, `scenario_reference.rs.md`, `sensitivity_reference.rs.md`, `shutdown_window_proposal.rs.md`, `spare_part_requirement_proposal.rs.md`, `verification.rs.md`.

# Integration

```text
approved constraint owners and advisory calculation results
   ↓
maintenance optimisation public boundary
   ↓
maintenance planner and human approver
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by scenario ID, feasibility and declared scoring tie order rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying scenario ID, objective and constraint revisions, evaluation basis and feasibility state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

See [M122-G](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.

**File-specific proposed acceptance (NotRun):** Facade sees proposed replacement calendar and missing independent constraint review. Reader returns proposal and incomplete review without altering schedule.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g`. This is design qualification only; execution and owner acceptance remain NotRun.
