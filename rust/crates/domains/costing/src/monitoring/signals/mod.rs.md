<!-- Src Monitoring Signals module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named signals module interfaces, including `abnormal_overhead_signal.rs`, `cost_overrun_signal.rs`, `duplicate_cost_signal.rs`, `idle_capacity_signal.rs`, `margin_deterioration_signal.rs`, `material_waste_signal.rs`, `reconciliation_failure_signal.rs`, `stale_cost_rate_signal.rs`, `unallocated_cost_signal.rs`. The pinned owner design declares `src/monitoring/signals/mod.rs` at line 2374.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Declare only these mapped child interfaces: `abnormal_overhead_signal.rs`, `cost_overrun_signal.rs`, `duplicate_cost_signal.rs`, `idle_capacity_signal.rs`, `margin_deterioration_signal.rs`, `material_waste_signal.rs`, `reconciliation_failure_signal.rs`, `stale_cost_rate_signal.rs`, `unallocated_cost_signal.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `abnormal_overhead_signal.rs`, `cost_overrun_signal.rs`, `duplicate_cost_signal.rs`, `idle_capacity_signal.rs`, `margin_deterioration_signal.rs`, `material_waste_signal.rs`, `reconciliation_failure_signal.rs`, `stale_cost_rate_signal.rs`, `unallocated_cost_signal.rs`. Importing the group dispatches no work.

# Integration

~~~text
pinned qualified cost and evidence snapshots
   ↓
Src Monitoring Signals module boundary
   ↓
report readers and control owners
~~~

# Scalability

No semantic limit is imposed on legitimate monitoring / signals module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness. In a synthetic composition fixture, import each previously qualified child (`abnormal_overhead_signal.rs`, `cost_overrun_signal.rs`, `duplicate_cost_signal.rs`, `idle_capacity_signal.rs`, `margin_deterioration_signal.rs`, `material_waste_signal.rs`, `reconciliation_failure_signal.rs`, `stale_cost_rate_signal.rs`, `unallocated_cost_signal.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
