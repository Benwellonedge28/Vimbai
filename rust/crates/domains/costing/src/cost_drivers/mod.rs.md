<!-- Src Cost Drivers composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `cost_driver.rs`, `cost_driver_definition.rs`, `cost_driver_evidence.rs`, `cost_driver_measurement.rs`, `cost_driver_rate.rs`, `cost_driver_registry.rs`, `cost_driver_relationship.rs`. The pinned owner design declares `src/cost_drivers/mod.rs` at line 672.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Declare only these mapped child interfaces: `categories/`, `cost_driver.rs`, `cost_driver_definition.rs`, `cost_driver_evidence.rs`, `cost_driver_measurement.rs`, `cost_driver_rate.rs`, `cost_driver_registry.rs`, `cost_driver_relationship.rs`, `validation/`. Registration does not execute work. Preserve child authority for `cost_driver.rs`, `cost_driver_definition.rs`, `cost_driver_evidence.rs`, `cost_driver_measurement.rs`, `cost_driver_rate.rs`, `cost_driver_registry.rs`, `cost_driver_relationship.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
scoped pool balances and qualified dated driver observations
   ↓
Src Cost Drivers composition contract
   ↓
allocation reconciliation and cost object projections
~~~

# Scalability

No semantic limit is imposed on legitimate cost drivers module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100.01 with three equal weights at 2dp assigns 33.34, 33.34, 33.33 in stable recipient-ID order. A zero-total basis records UndefinedBasis and all USD 100.01 unassigned; a retry cannot allocate twice. Independently exercise the boundary with `cost_driver.rs`, `cost_driver_definition.rs`, `cost_driver_evidence.rs`, `cost_driver_measurement.rs`, `cost_driver_rate.rs`, `cost_driver_registry.rs`, `cost_driver_relationship.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
