# Ownership

This file owns the activity based module surface contract for Costing `activity_based`. Planned target `src/activity_based/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 1018.

Exact planned placement: [pinned master](../../COSTING-DESIGN.md) at source line 1018; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Declare only these mapped child interfaces: `abc_execution.rs`, `abc_model.rs`, `abc_result.rs`, `activity_cost_object_assignment.rs`, `activity_cost_pool.rs`, `activity_driver_assignment.rs`, `activity_rate_record.rs`, `activity_registry.rs`, `hierarchy/`, `reconciliation/`, `resource_activity_assignment.rs`. Registration does not execute work.

Reconciliation rule: The registered activity-based boundary keeps resource allocation and activity-to-object assignment as separate typed source portions; the same portion is never qualified twice across methods. Exact direct child contracts: `abc_execution.rs`, `abc_model.rs`, `abc_result.rs`, `activity_cost_object_assignment.rs`, `activity_cost_pool.rs`, `activity_driver_assignment.rs`, `activity_rate_record.rs`, `activity_registry.rs`, `hierarchy/mod.rs`, `reconciliation/mod.rs`, `resource_activity_assignment.rs`. Direct child contracts: `abc_execution.rs`, `abc_model.rs`, `abc_result.rs`, `activity_cost_object_assignment.rs`, `activity_cost_pool.rs`, `activity_driver_assignment.rs`, `activity_rate_record.rs`, `activity_registry.rs`, `hierarchy/mod.rs`, `reconciliation/mod.rs`, `resource_activity_assignment.rs`.

# Integration

```text
resource costs, activity drivers and model selections
   ↓
activity based module surface
   ↓
activity attribution and reconciliation
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate activity based module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic source portion P1 has a recorded allocation weight vector 3:1; an independent second method refers to P1 again. The composed result retains both original references, marks AttributionConflict, and no cost capture or journal mutation occurs.

Use [G](../../COSTING-ACCEPTANCE-149.md#g) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
