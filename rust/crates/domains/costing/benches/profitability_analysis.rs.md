<!-- Profitability analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned profitability analysis measurement workload for Costing. Planned target `benches/profitability_analysis.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 3871. The pinned owner design declares `benches/profitability_analysis.rs` at line 3871.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Qualified profitability timing is meaningful only with complete scoped figures and recognized exact units; missing cost is not zero. Preserve complete result counts under a fixed qualified fixture. Performance measurements cannot qualify a backend or approve a financial result. Profitability analysis carries evidence for the comparison basis, exact amount/currency and sign convention. An undefined ratio is distinct from a verified zero.

# Integration

~~~text
pinned heterogeneous fixtures
   ↓
Profitability analysis
   ↓
performance qualification
~~~

# Scalability

No semantic limit is imposed on legitimate profitability analysis inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`BenchmarkBlocked`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `FixtureId`, `ProviderId`, `Workload`, `RunSeed`, `Limits`, `Latency`, `PeakMemory`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Archived integration scenario: Run cold and warm passes with sparse and dense scopes, stable input, resource budgets, exact output count and cancellation; keep baseline measurements separate from acceptance. Isolated module check: USD120 revenue and USD80 cost gives USD40 only when complete; separate missing charge evidence instead of assuming zero.
