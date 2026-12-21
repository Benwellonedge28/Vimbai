# Ownership

This file owns actuarial integration public boundary in the Maintenance `actuarial_integration` namespace. It is the implementation contract for planned `src/actuarial_integration/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 2220 for `rust/crates/domains/maintenance/src/actuarial_integration/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own model implementation, pricing or generic mathematics. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `censored_observations.rs`, `competing_risk_reference.rs`, `equipment_population.rs`, `expected_maintenance_cost_reference.rs`, `exponential_model_reference.rs`, `exposure_definition.rs`, `failure_frequency_reference.rs`, `failure_observations.rs`, `hazard_model_reference.rs`, `model_validation_reference.rs`, `remaining_useful_life_reference.rs`, `repair_severity_reference.rs`, `scenario_reference.rs`, `survival_model_reference.rs`, `uncertainty_reference.rs`, `verification.rs`, `warranty_exposure_reference.rs`, `weibull_model_reference.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Expose ordinary office asset actuarial metadata references and evidence coverage via separate child record readers, not probability models or equipment guidance.

Exact direct planned child contracts: `censored_observations.rs.md`, `competing_risk_reference.rs.md`, `equipment_population.rs.md`, `expected_maintenance_cost_reference.rs.md`, `exponential_model_reference.rs.md`, `exposure_definition.rs.md`, `failure_frequency_reference.rs.md`, `failure_observations.rs.md`, `hazard_model_reference.rs.md`, `model_validation_reference.rs.md`, `remaining_useful_life_reference.rs.md`, `repair_severity_reference.rs.md`, `scenario_reference.rs.md`, `survival_model_reference.rs.md`, `uncertainty_reference.rs.md`, `verification.rs.md`, `warranty_exposure_reference.rs.md`, `weibull_model_reference.rs.md`.

# Integration

```text
qualified population and actuarial owner
   ↓
actuarial integration public boundary
   ↓
maintenance planning reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by cohort ID and risk-origin/episode ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying cohort ID, exposure basis/unit, model/validation edition, as-of, coverage, result status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): A furniture warranty exposure reference exists while source model-validation reference is missing. Composed record output retains exposure and missing validation independently.

Case trace: [m122-a](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-a).

See [M122-A](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-a) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
