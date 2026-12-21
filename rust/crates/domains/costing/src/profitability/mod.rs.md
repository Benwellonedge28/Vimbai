# Ownership

This file owns the profitability module surface contract for Costing `profitability`. Planned target `src/profitability/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 2075.

Exact planned placement: [pinned master](../../COSTING-DESIGN.md) at source line 2075; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `analysis/`, `dimensions/`, `profitability_model.rs`, `profitability_request.rs`, `profitability_result.rs`. Registration does not execute work.

Reconciliation rule: Profitability composition retains scenario, dimension and measurement basis independently from observed result provenance; an undefined metric must not appear as qualified zero. Exact direct child contracts: `analysis/mod.rs`, `dimensions/mod.rs`, `profitability_model.rs`, `profitability_request.rs`, `profitability_result.rs`. Direct child contracts: `analysis/mod.rs`, `dimensions/mod.rs`, `profitability_model.rs`, `profitability_request.rs`, `profitability_result.rs`.

# Integration

```text
approved exact costs and scenario inputs
   ↓
profitability module surface
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate profitability module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic dimension result A explicitly measured zero and hypothetical result B with undefined denominator; preserve zero and undefined states with their original source editions, and do not create a recognized actual or business write.

Use [L](../../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
