<!-- Src Allocation Methods module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named methods module interfaces, including `activity_allocation.rs`, `custom_allocation_reference.rs`, `direct_allocation.rs`, `multi_stage_allocation.rs`, `proportional_allocation.rs`, `reciprocal_allocation.rs`, `step_down_allocation.rs`, `weighted_allocation.rs`. The pinned owner design declares `src/allocation/methods/mod.rs` at line 819.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Declare only these mapped child interfaces: `activity_allocation.rs`, `custom_allocation_reference.rs`, `direct_allocation.rs`, `multi_stage_allocation.rs`, `proportional_allocation.rs`, `reciprocal_allocation.rs`, `step_down_allocation.rs`, `weighted_allocation.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `activity_allocation.rs`, `custom_allocation_reference.rs`, `direct_allocation.rs`, `multi_stage_allocation.rs`, `proportional_allocation.rs`, `reciprocal_allocation.rs`, `step_down_allocation.rs`, `weighted_allocation.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped pool balances and qualified dated driver observations
   ↓
Src Allocation Methods module boundary
   ↓
allocation reconciliation and cost object projections
~~~

# Scalability

No semantic limit is imposed on legitimate allocation / methods module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100.01 with three equal weights at 2dp assigns 33.34, 33.34, 33.33 in stable recipient-ID order. A zero-total basis records UndefinedBasis and all USD 100.01 unassigned; a retry cannot allocate twice. In a synthetic composition fixture, import each previously qualified child (`activity_allocation.rs`, `custom_allocation_reference.rs`, `direct_allocation.rs`, `multi_stage_allocation.rs`, `proportional_allocation.rs`, `reciprocal_allocation.rs`, `step_down_allocation.rs`, `weighted_allocation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
