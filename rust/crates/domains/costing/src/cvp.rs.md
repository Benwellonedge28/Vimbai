# cvp.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A desired return on sales may be sent as text, as every amount is. Until 2026-12-27 one sent as text was passed over in silence.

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/cvp.rs` to the master-planned future façade `rust/crates/domains/costing/src/cvp/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:1937`). The current flat module remains the single active implementation. Current source SHA-256: `5c9b8adb37b232ff8dfc5ffc6f6e77635f25f206319c1f3ab3fabcbde7b10043`, predecessor design SHA-256: `f233eb0c3496f23df477a00b10c9f6e5c6fb79b8103b6f93d874523f58be673f`. The current owner contract describes: Pin fixed costs, exact price and variable costs plus admitted linear range before break-even analysis.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `cvp.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_analysis` (L147), `quick_analysis` (L218), `contribution` (L245), `target_profit` (L271), `multi_product` (L310), `analyses` (L386), `analysis` (L403).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
cvp flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`cvp_model.rs.md`](cvp/cvp_model.rs.md) (SHA-256 `213be1d1528591515d9db1f6f2f0ea3002404bc3899d48cb031b086445ab996b`).
- [`cvp_request.rs.md`](cvp/cvp_request.rs.md) (SHA-256 `f1f6ea3e474b1e103f4801d254cc053c0b273c1b5a49efab454b83a4a27a2ca4`).
- [`cvp_result.rs.md`](cvp/cvp_result.rs.md) (SHA-256 `4ebcac9fa7b1e10bbcd0ab46d0dd1c80dbef364fad7a8ec46449a50a73470c6c`).
- [`cvp_assumptions.rs.md`](cvp/cvp_assumptions.rs.md) (SHA-256 `7ac107fc561abcdc16224ac5a33129b8158d44589a4a99dcfcfc31ad09f8ec91`).
- [`contribution_profile.rs.md`](cvp/contribution_profile.rs.md) (SHA-256 `186992041db88a3b04f1aa73112e8a7f20e7a1434897db4a034e692b8964636b`).
- [`fixed_cost_reference.rs.md`](cvp/fixed_cost_reference.rs.md) (SHA-256 `dec324c785e8815d2c9bf115a74de1a8818581be7312b7b802b42978d0c0ad9e`).
- [`variable_cost_reference.rs.md`](cvp/variable_cost_reference.rs.md) (SHA-256 `febfee082417169dda1c8476acf729f2434099848b2a610dbacf0ea71c619e63`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-5207 (NotRun).** Compare the pinned `create_analysis` declaration at source line 147 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_break_even_is_units_of_contribution_against_the_fixed_cost`, `a_price_under_variable_cost_leaves_no_break_even_at_all`, `nothing_is_expected_to_sell_so_safety_is_zero_rather_than_a_division`, `a_target_profit_needs_a_contribution_to_stand_on`, `a_mix_is_weighted_by_how_much_of_it_each_product_is`, `a_mix_that_earns_nothing_has_no_break_even_revenue`, `a_contribution_is_exact_at_the_cent`, `stored_analyses_are_listed_and_fetched_within_the_callers_book`, `an_analysis_that_is_not_the_callers_is_a_404` No source migration, build, or runtime acceptance was performed.
