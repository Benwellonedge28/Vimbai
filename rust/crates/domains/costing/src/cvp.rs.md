# cvp.rs design contract

**Contract:** TRUST8-061 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/cvp.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin fixed costs, exact price and variable costs plus admitted linear range before break-even analysis.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BreakEvenUndefined cannot report finite positive result at nonpositive contribution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-061-A1

Fixed 100, price 15, variable 10 gives 20 units in qualified model only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Break-even infeasibility and whole-unit targets

### Ownership

This file owns exact advisory feasibility under approved cost model.

### Does not own

This file does not own changing prices or booking effects.

### Invariants

Preserve legacy null/zero presentation. Qualified positive fixed cost with nonpositive contribution is infeasible, not zero or infinity. For indivisible units with positive contribution report rounded-up feasible output plus exact estimate under explicit policy.

### Integration

~~~text
Approved cost model inputs
   ↓
Break-even infeasibility and whole-unit targets
   ↓
Advisory CVP comparison
~~~

### Scalability

Keep infeasible candidates visible.

### Determinism

Pin exact model revision, units and rounding rules.

### Resource safety

Validate Money and dimensions before comparison.

### Errors

Infeasible, RatioUndefined, ModelMismatch.

### Serialization

Fixed cost, contribution, exact scalar/rounded quantity and status.

### Testing

**Proposed; NotRun.** USD80 fixed and 10 contribution →8 units; zero contribution is infeasible, not zero units.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the cvp module surface contract for Costing `cvp`. Planned target `src/cvp/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 1937.

Future planned module rust/crates/domains/costing/src/cvp/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 1937.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `analysis/`, `contribution_profile.rs`, `cvp_assumptions.rs`, `cvp_model.rs`, `cvp_request.rs`, `cvp_result.rs`, `fixed_cost_reference.rs`, `multi_product/`, `scenarios/`, `variable_cost_reference.rs`. Registration does not execute work. The [current flat Rust module](cvp.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/cvp/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat CVP source remains active; planned facade separates scenario input revision, supplied analysis and missing result, without promoting forecast to actuals. Exact direct child designs: `analysis/mod.rs.md`, `contribution_profile.rs.md`, `cvp_assumptions.rs.md`, `cvp_model.rs.md`, `cvp_request.rs.md`, `cvp_result.rs.md`, `fixed_cost_reference.rs.md`, `multi_product/mod.rs.md`, `scenarios/mod.rs.md`, `variable_cost_reference.rs.md`.

# Integration

```text
approved exact costs and scenario inputs
   ↓
cvp module surface
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate cvp module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture S2 predicted break-even with no actual; ten exact child contracts, preserve forecast label and no actual mutation.

Use [L](../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
