# Ownership

This file owns the cvp / analysis module surface contract for Costing `cvp/analysis`. Planned target `src/cvp/analysis/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 1947.

Exact planned location: [pinned master](../../../COSTING-DESIGN.md) line 1947; design only, not implementation or execution evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `break_even_quantity.rs`, `break_even_revenue.rs`, `contribution_margin.rs`, `contribution_margin_ratio.rs`, `feasibility_result.rs`, `margin_of_safety.rs`, `operating_leverage.rs`, `target_profit_volume.rs`. Registration does not execute work.

Reconciliation rule: Analysis results preserve scenario edition and distinguish numeric zero, undefined ratio and absent evidence. Exact direct child contracts: `break_even_quantity.rs`, `break_even_revenue.rs`, `contribution_margin.rs`, `contribution_margin_ratio.rs`, `feasibility_result.rs`, `margin_of_safety.rs`, `operating_leverage.rs`, `target_profit_volume.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
approved exact costs and scenario inputs
   ↓
cvp / analysis module surface
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate cvp / analysis module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture scenario S1 returns zero contribution and S2 provides no result; expose exact zero and absent separately.

Use [L](../../../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
