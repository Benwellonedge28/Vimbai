# Ownership

This file owns the profitability / dimensions module surface contract for Costing `profitability/dimensions`. Planned target `src/profitability/dimensions/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 2081.

Exact planned placement: [pinned master](../../../COSTING-DESIGN.md) at source line 2081; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `channel_profitability.rs`, `contract_profitability.rs`, `customer_profitability.rs`, `location_profitability.rs`, `product_profitability.rs`, `project_profitability.rs`, `segment_profitability.rs`, `service_profitability.rs`. Registration does not execute work.

Reconciliation rule: Dimension identity and scope are retained independently of projected figures; equal numeric estimates in different dimensions or editions cannot become a single verified actual by composition. Exact direct child contracts: `channel_profitability.rs`, `contract_profitability.rs`, `customer_profitability.rs`, `location_profitability.rs`, `product_profitability.rs`, `project_profitability.rs`, `segment_profitability.rs`, `service_profitability.rs`. Direct child contracts: `channel_profitability.rs`, `contract_profitability.rs`, `customer_profitability.rs`, `location_profitability.rs`, `product_profitability.rs`, `project_profitability.rs`, `segment_profitability.rs`, `service_profitability.rs`.

# Integration

```text
approved exact costs and scenario inputs
   ↓
profitability / dimensions module surface
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate profitability / dimensions module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Read two synthetic projection records labelled X, one location and one channel, both numeric 10 and different edition references; they remain separate projected values, an unknown comparable-basis record stays unresolved, and no source write occurs.

Use [L](../../../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
