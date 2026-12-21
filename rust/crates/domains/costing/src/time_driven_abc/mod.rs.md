<!-- Src Time Driven Abc interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activity_duration.rs`, `capacity_cost_rate.rs`, `practical_capacity_reference.rs`, `resource_group.rs`, `tdabc_execution.rs`, `tdabc_model.rs`, `tdabc_reconciliation.rs`, `tdabc_result.rs`, `time_equation.rs`, `time_equation_version.rs`, `unused_capacity_cost.rs`. The pinned owner design declares `src/time_driven_abc/mod.rs` at line 1053.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record resource-to-activity and activity-to-object steps separately. Units of consumption are not priced costs until qualified arithmetic runs. Hybrid methods may not claim the same source component twice. Declare only these mapped child interfaces: `activity_duration.rs`, `capacity_cost_rate.rs`, `practical_capacity_reference.rs`, `resource_group.rs`, `tdabc_execution.rs`, `tdabc_model.rs`, `tdabc_reconciliation.rs`, `tdabc_result.rs`, `time_equation.rs`, `time_equation_version.rs`, `unused_capacity_cost.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `activity_duration.rs`, `capacity_cost_rate.rs`, `practical_capacity_reference.rs`, `resource_group.rs`, `tdabc_execution.rs`, `tdabc_model.rs`, `tdabc_reconciliation.rs`, `tdabc_result.rs`, `time_equation.rs`, `time_equation_version.rs`, `unused_capacity_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
resource costs, activity drivers and model selections
   ↓
Src Time Driven Abc interface composition
   ↓
activity attribution and reconciliation
~~~

# Scalability

No semantic limit is imposed on legitimate time driven abc module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`DriverMissing`, `DimensionMismatch`, `AttributionConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ActivityId`, `ResourceCostId`, `DriverUnit`, `ModelRevision`, `ObjectId`, `ExactAmount`, `RemainingAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict. For this module, compare closure over `activity_duration.rs`, `capacity_cost_rate.rs`, `practical_capacity_reference.rs`, `resource_group.rs`, `tdabc_execution.rs`, `tdabc_model.rs`, `tdabc_reconciliation.rs`, `tdabc_result.rs`, `time_equation.rs`, `time_equation_version.rs`, `unused_capacity_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
