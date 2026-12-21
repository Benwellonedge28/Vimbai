<!-- Costing pricing analysis request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the pricing analysis request contract for Costing `pricing_analysis`. Planned target `src/pricing_analysis/pricing_analysis_request.rs` appears in the pinned master at source line 2054.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Carry pricing analysis request as a typed input or output of the declared pricing analysis contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
approved exact costs and scenario inputs
   ↓
Costing pricing analysis request contract
   ↓
decision review
~~~

# Scalability

No semantic limit is imposed on legitimate pricing analysis request inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 80 fixed cost and USD 10 unit contribution break even at 8 units; with zero contribution and positive fixed cost the result is infeasible, not zero units or estimated success. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for pricing analysis request from another Book or owner revision. The current pricing analysis request evidence must not qualify, even with equal values; neither record is rewritten.
