<!-- Activity based costing; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned activity based costing measurement workload for Costing. Planned target `benches/activity_based_costing.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 3867. The pinned owner design declares `benches/activity_based_costing.rs` at line 3867.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Qualify the same allocation basis and exact retained source totals before comparing activity-based costing speed. Preserve complete result counts under a fixed qualified fixture. Performance measurements cannot qualify a backend or approve a financial result. Carry activity based costing as a typed input or output of the declared benches contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
pinned heterogeneous fixtures
   ↓
Activity based costing
   ↓
performance qualification
~~~

# Scalability

No semantic limit is imposed on legitimate activity based costing inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`BenchmarkBlocked`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `FixtureId`, `ProviderId`, `Workload`, `RunSeed`, `Limits`, `Latency`, `PeakMemory`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Archived integration scenario: Run cold and warm passes with sparse and dense scopes, stable input, resource budgets, exact output count and cancellation; keep baseline measurements separate from acceptance. Isolated module check: USD120 pool with 1:2 measured driver splits USD40/USD80; retain exact source/edition and zero driver distinctly.
