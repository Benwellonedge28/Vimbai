<!-- Src Actuarial Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `absence_frequency_reference.rs`, `benefit_obligation_reference.rs`, `departmental_exposure.rs`, `insurance_exposure_reference.rs`, `loss_severity_reference.rs`, `model_applicability.rs`, `model_validation_reference.rs`, `operational_loss_observations.rs`, `pension_exposure_reference.rs`, `scenario_distribution_reference.rs`, `service_demand_observations.rs`, `service_failure_frequency_reference.rs`, `stochastic_cost_reference.rs`, `uncertainty_reference.rs`, `workforce_population_reference.rs`, `workforce_turnover_reference.rs`. The pinned owner design declares `src/actuarial_integration/mod.rs` at line 2196.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`absence_frequency_reference`, `benefit_obligation_reference`, `departmental_exposure`, `insurance_exposure_reference`, `loss_severity_reference`, `model_applicability`, `model_validation_reference`, `operational_loss_observations`, `pension_exposure_reference`, `scenario_distribution_reference`, `service_demand_observations`, `service_failure_frequency_reference`, `stochastic_cost_reference`, `uncertainty_reference`, `verification`, `workforce_population_reference`, `workforce_turnover_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `absence_frequency_reference.rs`, `benefit_obligation_reference.rs`, `departmental_exposure.rs`, `insurance_exposure_reference.rs`, `loss_severity_reference.rs`, `model_applicability.rs`, `model_validation_reference.rs`, `operational_loss_observations.rs`, `pension_exposure_reference.rs`, `scenario_distribution_reference.rs`, `service_demand_observations.rs`, `service_failure_frequency_reference.rs`, `stochastic_cost_reference.rs`, `uncertainty_reference.rs`, `workforce_population_reference.rs`, `workforce_turnover_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified actuarial and HR evidence
   ↓
Src Actuarial Integration interface composition
   ↓
Departmental planning references
~~~

# Scalability

No semantic limit is imposed on valid actuarial integration records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `model_ref`, `edition`, `measure`, `unit`, `population_ref`, `period`, `confidence`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Model and measurement applicability (NotRun). A forecast and a measured result both show 12 with different periods or units; do not qualify them as comparable. Evidence missing for half the population must yield explicitly incomplete coverage; a recommendation, model or environmental target creates no authoritative outcome. For this module, compare closure over `absence_frequency_reference.rs`, `benefit_obligation_reference.rs`, `departmental_exposure.rs`, `insurance_exposure_reference.rs`, `loss_severity_reference.rs`, `model_applicability.rs`, `model_validation_reference.rs`, `operational_loss_observations.rs`, `pension_exposure_reference.rs`, `scenario_distribution_reference.rs`, `service_demand_observations.rs`, `service_failure_frequency_reference.rs`, `stochastic_cost_reference.rs`, `uncertainty_reference.rs`, `workforce_population_reference.rs`, `workforce_turnover_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
