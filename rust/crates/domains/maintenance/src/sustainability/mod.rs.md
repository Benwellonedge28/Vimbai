<!-- Src Sustainability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `environmental_incident_reference.rs`, `equipment_efficiency_history.rs`, `leakage_observation.rs`, `lifecycle_extension_evidence.rs`, `lubricant_consumption_evidence.rs`, `reconciliation.rs`, `remanufactured_component_reference.rs`, `resource_consumption_evidence.rs`, `reusable_component_reference.rs`, `waste_generation_evidence.rs`. The pinned owner design declares `src/sustainability/mod.rs` at line 2272.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `energy_efficiency_evidence.rs`, `environmental_incident_reference.rs`, `equipment_efficiency_history.rs`, `leakage_observation.rs`, `lifecycle_extension_evidence.rs`, `lubricant_consumption_evidence.rs`, `reconciliation.rs`, `remanufactured_component_reference.rs`, `resource_consumption_evidence.rs`, `reusable_component_reference.rs`, `waste_generation_evidence.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `environmental_incident_reference.rs`, `equipment_efficiency_history.rs`, `leakage_observation.rs`, `lifecycle_extension_evidence.rs`, `lubricant_consumption_evidence.rs`, `reconciliation.rs`, `remanufactured_component_reference.rs`, `resource_consumption_evidence.rs`, `reusable_component_reference.rs`, `waste_generation_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified maintenance quantities and Environmental evidence
   ↓
Src Sustainability interface composition
   ↓
sustainability projection reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by period, work ID and source record revision rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying equipment/work revision, quantity and unit, report period and evidence quality. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Measured resource is not a filing. Record 5 L measured consumption for one work revision, an estimate for another, and one observed waste record. Keep quantity provenance and no linked disposition or filing. Replaying a superseded observation does not add volume; nonmatching units require a qualified conversion or explicit unresolved outcome. For this module, compare closure over `environmental_incident_reference.rs`, `equipment_efficiency_history.rs`, `leakage_observation.rs`, `lifecycle_extension_evidence.rs`, `lubricant_consumption_evidence.rs`, `reconciliation.rs`, `remanufactured_component_reference.rs`, `resource_consumption_evidence.rs`, `reusable_component_reference.rs`, `waste_generation_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
