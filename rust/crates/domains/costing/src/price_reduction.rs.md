# price_reduction.rs design contract

**Contract:** TRUST8-065 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/price_reduction.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Calculate proposed modeled price from exact effective base and approved reduction context; rounding separate and no catalogue write.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PriceRuleScopeMismatch refuses operation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-065-A1

10% of 125 yields exact 12.5 reduction and 112.5 estimate only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep margin recommendations advisory

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e723fa2233cac22b2cec545c2e2e08fc6b8dbdde`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing advisory owner

**Typed input and preconditions:** PriceRevision, exact scenario, CostCut and compatible quantity; pinned reports null break-even with nonpositive contribution..

**Required result:** Return exact comparative value and explicit impossible break-even when appropriate, without trigger or repricing.

**Failure/no-effect boundary:** Recommendations never alter price catalog, stock or recognized margin.

**Acceptance cases (NotRun):**

- B113-22-A: Fractional input stays exact on qualified basis.
- B113-22-B: Nonpositive contribution is impossible break-even, not zero necessary sales.


## Reconciled implementation contract: Discount contribution model and legacy response compatibility

### Ownership

This file owns An administrative comparison of list price and discount scenarios as exact contribution values, pinned to currency, expected sales unit, and assumptions edition.

### Does not own

This file does not own Catalogue price activation, stock movement, sale completion, and posting.

### Invariants

Pinned discount_analysis assumes two points more volume for each percent off. Preserve that exact legacy scenario but label it the legacy demand rule; qualified projections require their own identified assumption, and do not qualify as realized margin.

### Integration

~~~text
Quote and demand assumption producer
   ↓
Discount contribution model and legacy response compatibility
   ↓
Costing comparison reader
~~~

### Scalability

Process levels under admitted row and decimal budgets; do not change input order

### Determinism

Freeze model and currency, keep currency-qualified arithmetic exact through final rounding

### Resource safety

Reject over-budget input without partially qualified rows

### Errors

InvalidDiscount, MissingModel, CurrencyMismatch or ResourceLimit; no saved price or journal

### Serialization

Encode named scenario, amount and currency, source edition and legacy display separately

### Testing

**Proposed; NotRun.** USD10 list, USD6 variable, 100 units projects USD400 unchanged base; ten percent off under legacy factor gives USD9, 120 units and USD360 contribution. Missing protected assumption must be unresolved, never treated as the legacy default.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the price reduction module surface contract for Costing `price_reduction`. Planned target `src/price_reduction/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 2029.

Future planned module rust/crates/domains/costing/src/price_reduction/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 2029.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

No-feasible solution, undefined ratio, exact zero and missing evidence are distinct. Require comparable cost, mix, price and capacity assumptions. Never post a projected margin or present it as a verified realized result. Declare only these mapped child interfaces: `capacity_constraint_reference.rs`, `contribution_comparison.rs`, `current_price_reference.rs`, `current_volume_reference.rs`, `demand_assumption.rs`, `expected_volume.rs`, `feasibility_assessment.rs`, `price_reduction_evidence.rs`, `price_reduction_model.rs`, `price_reduction_recommendation.rs`, `profit_preservation_analysis.rs`, `proposed_price.rs`, `required_volume_increase.rs`. Registration does not execute work. The [current flat Rust module](price_reduction.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/price_reduction/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat price reduction source remains active; planned child descriptors distinguish proposed price, observed price and component provenance rather than approving price automatically. Exact direct child designs: `capacity_constraint_reference.rs.md`, `contribution_comparison.rs.md`, `current_price_reference.rs.md`, `current_volume_reference.rs.md`, `demand_assumption.rs.md`, `expected_volume.rs.md`, `feasibility_assessment.rs.md`, `price_reduction_evidence.rs.md`, `price_reduction_model.rs.md`, `price_reduction_recommendation.rs.md`, `profit_preservation_analysis.rs.md`, `proposed_price.rs.md`, `required_volume_increase.rs.md`.

# Integration

```text
approved exact costs and scenario inputs
   ↓
price reduction module surface
   ↓
decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate price reduction module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedContribution`, `Infeasible`, `UnqualifiedScenario`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `CostBasis`, `Currency`, `SalesMix`, `Feasibility`, `Metrics`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture price proposal USD8 vs last observed USD10, preserve both labels; thirteen exact children without current price mutation.

Use [L](../COSTING-ACCEPTANCE-149.md#l) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/price_reduction.rs` to the master-planned future façade `rust/crates/domains/costing/src/price_reduction/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:2029`). The current flat module remains the single active implementation. Current source SHA-256: `e303b83019a2283e06750887d0ac10586179f148e93c1d0012ffc1faa0724ebd`, predecessor design SHA-256: `02327ed75a574112aee3f4ba312547b9accc2c53fd3760522b20dd15d881704c`. The current owner contract describes: Calculate proposed modeled price from exact effective base and approved reduction context; rounding separate and no catalogue write.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `price_reduction.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_analysis` (L72), `discount_analysis` (L153), `analyses` (L197).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
price_reduction flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`price_reduction_model.rs.md`](price_reduction/price_reduction_model.rs.md) (SHA-256 `71673026b3919a9e3b88d2237b6533ef94f2161c8c664adc86da0029278d4d51`).
- [`current_price_reference.rs.md`](price_reduction/current_price_reference.rs.md) (SHA-256 `989660c95fb5677b159b2757bc17937d2d007d1d21cffd439ac87b5c490dcdf0`).
- [`proposed_price.rs.md`](price_reduction/proposed_price.rs.md) (SHA-256 `8e82b2b10421a2f9fda51440b92a7037b6096b401e8f679a084add3850bb4dc8`).
- [`current_volume_reference.rs.md`](price_reduction/current_volume_reference.rs.md) (SHA-256 `fe2b20e1fddffde1201b04d1fd16b12043923327adc3365a5ad9f9cf3162eb98`).
- [`expected_volume.rs.md`](price_reduction/expected_volume.rs.md) (SHA-256 `182d4cda313c910cde28078893068adb31faf243839d29da017e94cbdb64e82d`).
- [`contribution_comparison.rs.md`](price_reduction/contribution_comparison.rs.md) (SHA-256 `400c3dafe7494c83bbd1d1e1f8ab29f64daec5f57e5c4db6c8c912625193363e`).
- [`required_volume_increase.rs.md`](price_reduction/required_volume_increase.rs.md) (SHA-256 `d8b61ef06e8521343186482ddfc8f3f8edf0703a68dc3a79cc6184203e5a64be`).
- [`profit_preservation_analysis.rs.md`](price_reduction/profit_preservation_analysis.rs.md) (SHA-256 `ef21a7498ea9458983c4febbc2140c7382877fa7e10aac9bd44b42c417c2b636`).
- [`capacity_constraint_reference.rs.md`](price_reduction/capacity_constraint_reference.rs.md) (SHA-256 `e35149d1761bb9ee39b80b32ec283e4936b38f9d8bcf7ea8dc93381e47988eab`).
- [`demand_assumption.rs.md`](price_reduction/demand_assumption.rs.md) (SHA-256 `33e5eec89289d89259688ae50b9ce7f52b98bac44719be0cd3153c94a0748ddf`).
- [`feasibility_assessment.rs.md`](price_reduction/feasibility_assessment.rs.md) (SHA-256 `47c054624bdf2247a8fc110801803c1d8aff7c86a3d1bad9d494aa8137b0d775`).
- [`price_reduction_recommendation.rs.md`](price_reduction/price_reduction_recommendation.rs.md) (SHA-256 `7ba2bf05ad84758428643fdf8ce9bba91a46ece9598c23e96d0fee6c87c09e40`).
- [`price_reduction_evidence.rs.md`](price_reduction/price_reduction_evidence.rs.md) (SHA-256 `57f205d1eb0c2ec51d31bc0b9ccc1db507de43f25e3d368568325e7836d68d51`).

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

**Proposed EXT142-FACADE-5309 (NotRun).** Compare the pinned `create_analysis` declaration at source line 72 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_reduction_that_earns_more_contribution_is_approved`, `the_units_of_a_reduction_are_exact`, `a_price_below_variable_cost_cannot_break_even_and_says_so_as_null`, `a_target_contribution_is_turned_back_into_a_price`, `a_long_price_keeps_every_digit_while_deciding`, `a_discount_that_loses_contribution_is_not_recommended`, `analyses_are_filtered_to_one_product_and_one_book` No source migration, build, or runtime acceptance was performed.
