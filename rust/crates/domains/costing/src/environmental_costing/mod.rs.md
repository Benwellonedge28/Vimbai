<!-- Src Environmental Costing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carbon_cost_reference.rs`, `community_programme_cost.rs`, `emissions_cost_reference.rs`, `environmental_compliance_cost.rs`, `environmental_cost_model.rs`, `environmental_cost_reconciliation.rs`, `environmental_externality_reference.rs`, `environmental_resource_cost.rs`, `pollution_control_cost.rs`, `public_service_cost.rs`, `restoration_cost_reference.rs`, `social_cost_estimate.rs`, `social_cost_evidence.rs`, `social_cost_model.rs`, `social_externality_reference.rs`, `social_resource_cost.rs`, `waste_treatment_cost.rs`, `water_consumption_cost.rs`. The pinned owner design declares `src/environmental_costing/mod.rs` at line 1733.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `carbon_cost_reference.rs`, `community_programme_cost.rs`, `emissions_cost_reference.rs`, `environmental_compliance_cost.rs`, `environmental_cost_model.rs`, `environmental_cost_reconciliation.rs`, `environmental_externality_reference.rs`, `environmental_resource_cost.rs`, `pollution_control_cost.rs`, `public_service_cost.rs`, `restoration_cost_reference.rs`, `social_cost_estimate.rs`, `social_cost_evidence.rs`, `social_cost_model.rs`, `social_externality_reference.rs`, `social_resource_cost.rs`, `waste_treatment_cost.rs`, `water_consumption_cost.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `carbon_cost_reference.rs`, `community_programme_cost.rs`, `emissions_cost_reference.rs`, `environmental_compliance_cost.rs`, `environmental_cost_model.rs`, `environmental_cost_reconciliation.rs`, `environmental_externality_reference.rs`, `environmental_resource_cost.rs`, `pollution_control_cost.rs`, `public_service_cost.rs`, `restoration_cost_reference.rs`, `social_cost_estimate.rs`, `social_cost_evidence.rs`, `social_cost_model.rs`, `social_externality_reference.rs`, `social_resource_cost.rs`, `waste_treatment_cost.rs`, `water_consumption_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Src Environmental Costing interface composition
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate environmental costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. For this module, compare closure over `carbon_cost_reference.rs`, `community_programme_cost.rs`, `emissions_cost_reference.rs`, `environmental_compliance_cost.rs`, `environmental_cost_model.rs`, `environmental_cost_reconciliation.rs`, `environmental_externality_reference.rs`, `environmental_resource_cost.rs`, `pollution_control_cost.rs`, `public_service_cost.rs`, `restoration_cost_reference.rs`, `social_cost_estimate.rs`, `social_cost_evidence.rs`, `social_cost_model.rs`, `social_externality_reference.rs`, `social_resource_cost.rs`, `waste_treatment_cost.rs`, `water_consumption_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
