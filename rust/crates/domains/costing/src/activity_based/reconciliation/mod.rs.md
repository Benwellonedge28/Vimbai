<!-- Src Activity Based Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `abc_allocation_reconciliation.rs`, `activity_cost_reconciliation.rs`, `resource_cost_reconciliation.rs`. The pinned owner design declares `src/activity_based/reconciliation/mod.rs` at line 1039.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Declare only these mapped child interfaces: `abc_allocation_reconciliation.rs`, `activity_cost_reconciliation.rs`, `resource_cost_reconciliation.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `abc_allocation_reconciliation.rs`, `activity_cost_reconciliation.rs`, `resource_cost_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Src Activity Based Reconciliation module boundary
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate activity based / reconciliation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. In a synthetic composition fixture, import each previously qualified child (`abc_allocation_reconciliation.rs`, `activity_cost_reconciliation.rs`, `resource_cost_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
