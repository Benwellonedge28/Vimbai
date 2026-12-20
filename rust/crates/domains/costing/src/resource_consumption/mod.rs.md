<!-- Src Resource Consumption interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actual_capacity_usage.rs`, `budgeted_capacity.rs`, `capacity_cost_rate.rs`, `capacity_cost_reconciliation.rs`, `capacity_profile.rs`, `consumption_reconciliation.rs`, `idle_capacity_cost.rs`, `normal_capacity.rs`, `practical_capacity.rs`, `resource_consumption.rs`, `resource_consumption_event.rs`, `resource_cost_assignment.rs`, `resource_efficiency.rs`, `resource_quantity.rs`, `resource_reference.rs`, `theoretical_capacity.rs`, `unused_capacity.rs`. The pinned owner design declares `src/resource_consumption/mod.rs` at line 1496.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `actual_capacity_usage.rs`, `budgeted_capacity.rs`, `capacity_cost_rate.rs`, `capacity_cost_reconciliation.rs`, `capacity_profile.rs`, `consumption_reconciliation.rs`, `idle_capacity_cost.rs`, `normal_capacity.rs`, `practical_capacity.rs`, `resource_consumption.rs`, `resource_consumption_event.rs`, `resource_cost_assignment.rs`, `resource_efficiency.rs`, `resource_quantity.rs`, `resource_reference.rs`, `theoretical_capacity.rs`, `unused_capacity.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `actual_capacity_usage.rs`, `budgeted_capacity.rs`, `capacity_cost_rate.rs`, `capacity_cost_reconciliation.rs`, `capacity_profile.rs`, `consumption_reconciliation.rs`, `idle_capacity_cost.rs`, `normal_capacity.rs`, `practical_capacity.rs`, `resource_consumption.rs`, `resource_consumption_event.rs`, `resource_cost_assignment.rs`, `resource_efficiency.rs`, `resource_quantity.rs`, `resource_reference.rs`, `theoretical_capacity.rs`, `unused_capacity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
cost pool and capacity/currency evidence
   ↓
Src Resource Consumption interface composition
   ↓
qualified costing snapshots
~~~

# Scalability

No semantic limit is imposed on legitimate resource consumption module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 84,000 over 28,000 machine-hours gives USD 3 per machine-hour and fully absorbs USD 84,000 at observed capacity; at zero hours the rate is undefined. For this module, compare closure over `actual_capacity_usage.rs`, `budgeted_capacity.rs`, `capacity_cost_rate.rs`, `capacity_cost_reconciliation.rs`, `capacity_profile.rs`, `consumption_reconciliation.rs`, `idle_capacity_cost.rs`, `normal_capacity.rs`, `practical_capacity.rs`, `resource_consumption.rs`, `resource_consumption_event.rs`, `resource_cost_assignment.rs`, `resource_efficiency.rs`, `resource_quantity.rs`, `resource_reference.rs`, `theoretical_capacity.rs`, `unused_capacity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
