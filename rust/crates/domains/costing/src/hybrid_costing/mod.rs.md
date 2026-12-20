<!-- Src Hybrid Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `cost_object_method_assignment.rs`, `duplicate_attribution_detection.rs`, `hybrid_cost_execution.rs`, `hybrid_cost_model.rs`, `hybrid_cost_reconciliation.rs`, `methodology_combination.rs`, `methodology_dependency.rs`, `methodology_stage.rs`. The pinned owner design declares `src/hybrid_costing/mod.rs` at line 1469.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Declare only these mapped child interfaces: `cost_object_method_assignment.rs`, `duplicate_attribution_detection.rs`, `hybrid_cost_execution.rs`, `hybrid_cost_model.rs`, `hybrid_cost_reconciliation.rs`, `methodology_combination.rs`, `methodology_dependency.rs`, `methodology_stage.rs`. Registration does not execute work. Preserve child authority for `cost_object_method_assignment.rs`, `duplicate_attribution_detection.rs`, `hybrid_cost_execution.rs`, `hybrid_cost_model.rs`, `hybrid_cost_reconciliation.rs`, `methodology_combination.rs`, `methodology_dependency.rs`, `methodology_stage.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Src Hybrid Costing composition contract
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate hybrid costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. Independently exercise the boundary with `cost_object_method_assignment.rs`, `duplicate_attribution_detection.rs`, `hybrid_cost_execution.rs`, `hybrid_cost_model.rs`, `hybrid_cost_reconciliation.rs`, `methodology_combination.rs`, `methodology_dependency.rs`, `methodology_stage.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
