<!-- Src Target Costing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allowable_cost.rs`, `component_cost_target.rs`, `cost_gap.rs`, `cost_reduction_requirement.rs`, `current_cost_reference.rs`, `desired_margin.rs`, `feasibility_assessment.rs`, `target_cost_evidence.rs`, `target_cost_model.rs`, `target_cost_revision.rs`, `target_selling_price_reference.rs`. The pinned owner design declares `src/target_costing/mod.rs` at line 1348.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `allowable_cost.rs`, `component_cost_target.rs`, `cost_gap.rs`, `cost_reduction_requirement.rs`, `current_cost_reference.rs`, `desired_margin.rs`, `feasibility_assessment.rs`, `target_cost_evidence.rs`, `target_cost_model.rs`, `target_cost_revision.rs`, `target_selling_price_reference.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `allowable_cost.rs`, `component_cost_target.rs`, `cost_gap.rs`, `cost_reduction_requirement.rs`, `current_cost_reference.rs`, `desired_margin.rs`, `feasibility_assessment.rs`, `target_cost_evidence.rs`, `target_cost_model.rs`, `target_cost_revision.rs`, `target_selling_price_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved exact costs and scenario inputs
   ↓
Src Target Costing interface composition
   ↓
decision review
~~~

# Scalability

No semantic limit is imposed on legitimate target costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 80 fixed cost and USD 10 unit contribution break even at 8 units; with zero contribution and positive fixed cost the result is infeasible, not zero units or estimated success. For this module, compare closure over `allowable_cost.rs`, `component_cost_target.rs`, `cost_gap.rs`, `cost_reduction_requirement.rs`, `current_cost_reference.rs`, `desired_margin.rs`, `feasibility_assessment.rs`, `target_cost_evidence.rs`, `target_cost_model.rs`, `target_cost_revision.rs`, `target_selling_price_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
