<!-- Src Equipment Costing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `depreciation_cost_reference.rs`, `electricity_cost.rs`, `energy_consumption_reference.rs`, `energy_cost_assignment.rs`, `energy_cost_reconciliation.rs`, `energy_loss_cost.rs`, `energy_source_reference.rs`, `energy_storage_cost.rs`, `energy_tariff_reference.rs`, `equipment_cost_reconciliation.rs`, `equipment_hourly_cost.rs`, `equipment_idle_cost.rs`, `equipment_operating_cost.rs`, `equipment_reference.rs`, `equipment_usage_reference.rs`, `fuel_cost.rs`, `maintenance_cost_reference.rs`, `renewable_energy_cost.rs`. The pinned owner design declares `src/equipment_costing/mod.rs` at line 1572.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `depreciation_cost_reference.rs`, `electricity_cost.rs`, `energy_consumption_reference.rs`, `energy_cost_assignment.rs`, `energy_cost_reconciliation.rs`, `energy_loss_cost.rs`, `energy_source_reference.rs`, `energy_storage_cost.rs`, `energy_tariff_reference.rs`, `equipment_cost_reconciliation.rs`, `equipment_hourly_cost.rs`, `equipment_idle_cost.rs`, `equipment_operating_cost.rs`, `equipment_reference.rs`, `equipment_usage_reference.rs`, `fuel_cost.rs`, `maintenance_cost_reference.rs`, `renewable_energy_cost.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `depreciation_cost_reference.rs`, `electricity_cost.rs`, `energy_consumption_reference.rs`, `energy_cost_assignment.rs`, `energy_cost_reconciliation.rs`, `energy_loss_cost.rs`, `energy_source_reference.rs`, `energy_storage_cost.rs`, `energy_tariff_reference.rs`, `equipment_cost_reconciliation.rs`, `equipment_hourly_cost.rs`, `equipment_idle_cost.rs`, `equipment_operating_cost.rs`, `equipment_reference.rs`, `equipment_usage_reference.rs`, `fuel_cost.rs`, `maintenance_cost_reference.rs`, `renewable_energy_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Src Equipment Costing interface composition
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate equipment costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. For this module, compare closure over `depreciation_cost_reference.rs`, `electricity_cost.rs`, `energy_consumption_reference.rs`, `energy_cost_assignment.rs`, `energy_cost_reconciliation.rs`, `energy_loss_cost.rs`, `energy_source_reference.rs`, `energy_storage_cost.rs`, `energy_tariff_reference.rs`, `equipment_cost_reconciliation.rs`, `equipment_hourly_cost.rs`, `equipment_idle_cost.rs`, `equipment_operating_cost.rs`, `equipment_reference.rs`, `equipment_usage_reference.rs`, `fuel_cost.rs`, `maintenance_cost_reference.rs`, `renewable_energy_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
