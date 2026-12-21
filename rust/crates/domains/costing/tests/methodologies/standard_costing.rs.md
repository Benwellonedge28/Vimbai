<!-- Standard Costing evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned standard costing verification for Costing `tests/methodologies`. Planned target `tests/methodologies/standard_costing.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3764. The pinned owner design declares `tests/methodologies/standard_costing.rs` at line 3764.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Carry standard costing as a typed input or output of the declared tests / methodologies contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Standard Costing evidence boundary
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate standard costing inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. At the standard costing boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry standard costing as a typed input or output of the declared tests / methodologies contract; do not infer it from a shared label, zero or unrelated owner status. Compare the independent source result, not an inferred write.
