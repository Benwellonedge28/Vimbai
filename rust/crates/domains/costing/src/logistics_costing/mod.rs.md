<!-- Src Logistics Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `distribution_cost.rs`, `freight_cost.rs`, `handling_cost.rs`, `inventory_acquisition_cost.rs`, `inventory_conversion_cost.rs`, `inventory_cost_assignment.rs`, `inventory_cost_reconciliation.rs`, `inventory_cost_reference.rs`, `inventory_cost_snapshot.rs`, `inventory_holding_cost.rs`, `inventory_loss_cost.rs`, `inventory_obsolescence_reference.rs`, `inventory_shortage_cost.rs`, `landed_cost_candidate.rs`, `last_mile_cost.rs`, `logistics_cost_object.rs`, `logistics_cost_reconciliation.rs`, `transport_cost.rs`, `warehousing_cost.rs`. The pinned owner design declares `src/logistics_costing/mod.rs` at line 1605.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `distribution_cost.rs`, `freight_cost.rs`, `handling_cost.rs`, `inventory_acquisition_cost.rs`, `inventory_conversion_cost.rs`, `inventory_cost_assignment.rs`, `inventory_cost_reconciliation.rs`, `inventory_cost_reference.rs`, `inventory_cost_snapshot.rs`, `inventory_holding_cost.rs`, `inventory_loss_cost.rs`, `inventory_obsolescence_reference.rs`, `inventory_shortage_cost.rs`, `landed_cost_candidate.rs`, `last_mile_cost.rs`, `logistics_cost_object.rs`, `logistics_cost_reconciliation.rs`, `transport_cost.rs`, `warehousing_cost.rs`. Registration does not execute work. Preserve child authority for `distribution_cost.rs`, `freight_cost.rs`, `handling_cost.rs`, `inventory_acquisition_cost.rs`, `inventory_conversion_cost.rs`, `inventory_cost_assignment.rs`, `inventory_cost_reconciliation.rs`, `inventory_cost_reference.rs`, `inventory_cost_snapshot.rs`, `inventory_holding_cost.rs`, `inventory_loss_cost.rs`, `inventory_obsolescence_reference.rs`, `inventory_shortage_cost.rs`, `landed_cost_candidate.rs`, `last_mile_cost.rs`, `logistics_cost_object.rs`, `logistics_cost_reconciliation.rs`, `transport_cost.rs`, `warehousing_cost.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Src Logistics Costing composition contract
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate logistics costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Independently exercise the boundary with `distribution_cost.rs`, `freight_cost.rs`, `handling_cost.rs`, `inventory_acquisition_cost.rs`, `inventory_conversion_cost.rs`, `inventory_cost_assignment.rs`, `inventory_cost_reconciliation.rs`, `inventory_cost_reference.rs`, `inventory_cost_snapshot.rs`, `inventory_holding_cost.rs`, `inventory_loss_cost.rs`, `inventory_obsolescence_reference.rs`, `inventory_shortage_cost.rs`, `landed_cost_candidate.rs`, `last_mile_cost.rs`, `logistics_cost_object.rs`, `logistics_cost_reconciliation.rs`, `transport_cost.rs`, `warehousing_cost.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
