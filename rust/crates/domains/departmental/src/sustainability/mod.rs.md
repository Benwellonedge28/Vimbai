<!-- Src Sustainability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `emission_attribution_reference.rs`, `energy_consumption_reference.rs`, `environmental_cost_reference.rs`, `environmental_target_reference.rs`, `material_consumption_reference.rs`, `reconciliation.rs`, `sustainability_performance_reference.rs`, `sustainability_project_reference.rs`, `sustainability_responsibility.rs`, `waste_generation_reference.rs`, `water_consumption_reference.rs`. The pinned owner design declares `src/sustainability/mod.rs` at line 2239.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`emission_attribution_reference`, `energy_consumption_reference`, `environmental_cost_reference`, `environmental_target_reference`, `material_consumption_reference`, `reconciliation`, `sustainability_performance_reference`, `sustainability_project_reference`, `sustainability_responsibility`, `waste_generation_reference`, `water_consumption_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `emission_attribution_reference.rs`, `energy_consumption_reference.rs`, `environmental_cost_reference.rs`, `environmental_target_reference.rs`, `material_consumption_reference.rs`, `reconciliation.rs`, `sustainability_performance_reference.rs`, `sustainability_project_reference.rs`, `sustainability_responsibility.rs`, `waste_generation_reference.rs`, `water_consumption_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Environmental owner and authorized project observations
   ↓
Src Sustainability interface composition
   ↓
Departmental sustainability reports
~~~

# Scalability

No semantic limit is imposed on valid sustainability records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `source_ref`, `measure`, `unit`, `interval`, `scope`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Model and measurement applicability (NotRun). A forecast and a measured result both show 12 with different periods or units; do not qualify them as comparable. Evidence missing for half the population must yield explicitly incomplete coverage; a recommendation, model or environmental target creates no authoritative outcome. For this module, compare closure over `emission_attribution_reference.rs`, `energy_consumption_reference.rs`, `environmental_cost_reference.rs`, `environmental_target_reference.rs`, `material_consumption_reference.rs`, `reconciliation.rs`, `sustainability_performance_reference.rs`, `sustainability_project_reference.rs`, `sustainability_responsibility.rs`, `waste_generation_reference.rs`, `water_consumption_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
