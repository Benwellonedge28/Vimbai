# Ownership

This file owns the activity based / hierarchy module surface contract for Costing `activity_based/hierarchy`. Planned target `src/activity_based/hierarchy/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 1030.

Exact planned placement: [pinned master](../../../COSTING-DESIGN.md) at source line 1030; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Declare only these mapped child interfaces: `batch_level_activity.rs`, `custom_activity_level.rs`, `customer_level_activity.rs`, `facility_level_activity.rs`, `product_level_activity.rs`, `unit_level_activity.rs`. Registration does not execute work.

Reconciliation rule: Activity level is a specific typed identity, not a common amount; resource contributions and activity-to-object allocations retain different source-component references. Exact direct child contracts: `batch_level_activity.rs`, `custom_activity_level.rs`, `customer_level_activity.rs`, `facility_level_activity.rs`, `product_level_activity.rs`, `unit_level_activity.rs`. Direct child contracts: `batch_level_activity.rs`, `custom_activity_level.rs`, `customer_level_activity.rs`, `facility_level_activity.rs`, `product_level_activity.rs`, `unit_level_activity.rs`.

# Integration

```text
resource costs, activity drivers and model selections
   ↓
activity based / hierarchy module surface
   ↓
activity attribution and reconciliation
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate activity based / hierarchy module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic source portion P1 with weight 3:1 yields distinct allocation descriptors A and B; reusing P1 under a second method labels AttributionConflict, even if combined total is identical, and no business record is written.

Use [G](../../../COSTING-ACCEPTANCE-149.md#g) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
