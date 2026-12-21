<!-- Src Pricing Analysis module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named pricing analysis module interfaces, including `cost_plus_pricing.rs`, `full_cost_recovery.rs`, `marginal_cost_pricing.rs`, `markup_analysis.rs`, `minimum_price_analysis.rs`, `price_sensitivity_reference.rs`, `pricing_analysis_request.rs`, `pricing_analysis_result.rs`, `pricing_constraint.rs`, `pricing_recommendation.rs`, `target_margin_pricing.rs`. The pinned owner design declares `src/pricing_analysis/mod.rs` at line 2053.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `cost_plus_pricing.rs`, `full_cost_recovery.rs`, `marginal_cost_pricing.rs`, `markup_analysis.rs`, `minimum_price_analysis.rs`, `price_sensitivity_reference.rs`, `pricing_analysis_request.rs`, `pricing_analysis_result.rs`, `pricing_constraint.rs`, `pricing_recommendation.rs`, `target_margin_pricing.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `cost_plus_pricing.rs`, `full_cost_recovery.rs`, `marginal_cost_pricing.rs`, `markup_analysis.rs`, `minimum_price_analysis.rs`, `price_sensitivity_reference.rs`, `pricing_analysis_request.rs`, `pricing_analysis_result.rs`, `pricing_constraint.rs`, `pricing_recommendation.rs`, `target_margin_pricing.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved exact costs and scenario inputs
   ↓
Src Pricing Analysis module boundary
   ↓
decision review
~~~

# Scalability

No semantic limit is imposed on legitimate pricing analysis module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 80 fixed cost and USD 10 unit contribution break even at 8 units; with zero contribution and positive fixed cost the result is infeasible, not zero units or estimated success. In a synthetic composition fixture, import each previously qualified child (`cost_plus_pricing.rs`, `full_cost_recovery.rs`, `marginal_cost_pricing.rs`, `markup_analysis.rs`, `minimum_price_analysis.rs`, `price_sensitivity_reference.rs`, `pricing_analysis_request.rs`, `pricing_analysis_result.rs`, `pricing_constraint.rs`, `pricing_recommendation.rs`, `target_margin_pricing.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
