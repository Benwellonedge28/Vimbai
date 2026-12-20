<!-- Costing cost object method assignment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cost object method assignment contract for Costing `hybrid_costing`. Planned target `src/hybrid_costing/cost_object_method_assignment.rs` appears in the pinned master at source line 1474.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Cost object method assignment is scoped and versioned; approval and activation are explicit, and replacement must preserve past reads.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Costing cost object method assignment contract
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate cost object method assignment inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. Separate synthetic fixture: Compare an explicit exact zero cost object method assignment from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
