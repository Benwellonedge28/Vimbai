<!-- Costing practical capacity reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the practical capacity reference contract for Costing `time_driven_abc`. Planned target `src/time_driven_abc/practical_capacity_reference.rs` appears in the pinned master at source line 1056.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Practical capacity reference carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Costing practical capacity reference contract
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate practical capacity reference inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for practical capacity reference from another Book or owner revision. The current practical capacity reference evidence must not qualify, even with equal values; neither record is rewritten.
