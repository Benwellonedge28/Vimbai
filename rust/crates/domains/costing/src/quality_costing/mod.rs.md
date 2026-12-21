<!-- Src Quality Costing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named quality costing module interfaces, including `abnormal_waste_cost.rs`, `appraisal_cost.rs`, `disposal_cost.rs`, `external_failure_cost.rs`, `internal_failure_cost.rs`, `normal_waste_cost.rs`, `prevention_cost.rs`, `quality_cost_comparison.rs`, `quality_cost_model.rs`, `quality_cost_reconciliation.rs`, `recovery_value_reference.rs`, `recycling_cost.rs`, `rework_cost.rs`, `scrap_cost.rs`, `spoilage_cost.rs`, `warranty_cost_reference.rs`, `waste_cost_reconciliation.rs`, `waste_reference.rs`. The pinned owner design declares `src/quality_costing/mod.rs` at line 1699.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `abnormal_waste_cost.rs`, `appraisal_cost.rs`, `disposal_cost.rs`, `external_failure_cost.rs`, `internal_failure_cost.rs`, `normal_waste_cost.rs`, `prevention_cost.rs`, `quality_cost_comparison.rs`, `quality_cost_model.rs`, `quality_cost_reconciliation.rs`, `recovery_value_reference.rs`, `recycling_cost.rs`, `rework_cost.rs`, `scrap_cost.rs`, `spoilage_cost.rs`, `warranty_cost_reference.rs`, `waste_cost_reconciliation.rs`, `waste_reference.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `abnormal_waste_cost.rs`, `appraisal_cost.rs`, `disposal_cost.rs`, `external_failure_cost.rs`, `internal_failure_cost.rs`, `normal_waste_cost.rs`, `prevention_cost.rs`, `quality_cost_comparison.rs`, `quality_cost_model.rs`, `quality_cost_reconciliation.rs`, `recovery_value_reference.rs`, `recycling_cost.rs`, `rework_cost.rs`, `scrap_cost.rs`, `spoilage_cost.rs`, `warranty_cost_reference.rs`, `waste_cost_reconciliation.rs`, `waste_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Src Quality Costing module boundary
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate quality costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. In a synthetic composition fixture, import each previously qualified child (`abnormal_waste_cost.rs`, `appraisal_cost.rs`, `disposal_cost.rs`, `external_failure_cost.rs`, `internal_failure_cost.rs`, `normal_waste_cost.rs`, `prevention_cost.rs`, `quality_cost_comparison.rs`, `quality_cost_model.rs`, `quality_cost_reconciliation.rs`, `recovery_value_reference.rs`, `recycling_cost.rs`, `rework_cost.rs`, `scrap_cost.rs`, `spoilage_cost.rs`, `warranty_cost_reference.rs`, `waste_cost_reconciliation.rs`, `waste_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
