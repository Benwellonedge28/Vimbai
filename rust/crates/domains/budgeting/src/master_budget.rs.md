# master_budget.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Budgets against what was spent, and forecasts.

| Rule | Where it is tested |
| --- | --- |
| A budget is on track while it is less than 5 percent out | `a_budget_inside_five_percent_is_on_track` |
| An account without an actual has no variance. It was 95 percent of the budget until 2026-12-27 | `an_account_without_an_actual_has_no_variance` |
| Spending without a budget has no percentage and needs attention | `spending_without_a_budget_has_no_percentage_and_needs_attention` |
| Less cost than planned is favourable, and so is more income, by `budget_type` or else the category | `an_underspend_is_favourable_and_the_net_reports_it_as_negative`, `more_income_than_planned_is_favourable` |
| The causes of a variance are the caller's own. They were the same two sentences for everybody | `more_income_than_planned_is_favourable` |
| A forecast grows from the latest period, not from all of them together | `a_forecast_grows_from_the_latest_period` |
| It needs a history and a rate | `a_forecast_without_a_history_or_a_rate_is_refused` |
| Each quarter has its own factor | `a_seasonal_factor_lands_on_the_quarter_its_period_falls_in` |
| A rolling forecast starts from the sales and costs that were sent | `a_rolling_forecast_starts_from_what_was_sent` |
| How far better and worse are is sent too, or there are none | `a_rolling_forecast_guesses_nothing` |
| In the comparison, a line without an actual is named and there are no totals. It counted as nothing spent until 2026-12-27 | `a_line_nobody_read_is_named_and_takes_the_totals_with_it` |
| Each line says whether it went the right way | `less_income_than_planned_is_unfavourable_line_by_line` |

**Contract:** TRUST8-053 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/master_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consolidate qualified components at common cut and valuation basis, net out only documented overlap.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MasterBudgetCoverageIncomplete missing component is not zero. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-053-A1

Components 10 and 15 produce 25. Absent second component leaves master incomplete, not 10. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Verified budget actual and pending observed receipts differ

### Ownership

This file owns plan/actual projection with pending status.

### Does not own

This file does not own spending authority or cash actions.

### Invariants

Legacy uses provided actuals and zero defaults. Qualified monitor includes only same-cut, same-scope owner-supported actual. Pending observation remains separate; missing basis cannot appear on target from a substituted zero.

### Integration

~~~text
Approved plan and qualified actual receipts
   ↓
Verified budget actual and pending observed receipts differ
   ↓
Variance monitoring
~~~

### Scalability

Page each category and surface omissions.

### Determinism

Pin plan, owner evidence and currency cut.

### Resource safety

Keep provisional figures scoped and nonoperative.

### Errors

ActualEvidenceUnqualified, CutMismatch, Incomplete.

### Serialization

Plan edition, exact qualified/pending values and receipts.

### Testing

**Proposed; NotRun.** USD100 budget, 70 qualified and 20 pending reports 70 actual, not 90.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the master budget module surface contract for Budgeting `master_budget`. The planned target `src/master_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 801.

The future planned module rust/crates/domains/budgeting/src/master_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 801.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `budget_dependency_graph.rs`, `component_budget.rs`, `component_dependency.rs`, `component_registry.rs`, `dependency_cycle_detection.rs`, `financial/`, `master_budget.rs`, `master_budget_definition.rs`, `master_budget_execution.rs`, `operating/`, `reconciliation/`. Importing them does not authorize a mutation. Keep the [existing flat module](master_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Distinguish a master-budget proposal edition from its constituent reference revisions and independently observed review result. Existing flat source remains the only runtime owner until a separately reviewed atomic transition preserves public imports and legacy responses. Direct child designs (not source): [budget_dependency_graph.rs.md](master_budget/budget_dependency_graph.rs.md), [component_budget.rs.md](master_budget/component_budget.rs.md), [component_dependency.rs.md](master_budget/component_dependency.rs.md), [component_registry.rs.md](master_budget/component_registry.rs.md), [dependency_cycle_detection.rs.md](master_budget/dependency_cycle_detection.rs.md), [mod.rs.md](master_budget/financial/mod.rs.md), [master_budget.rs.md](master_budget/master_budget.rs.md), [master_budget_definition.rs.md](master_budget/master_budget_definition.rs.md), [master_budget_execution.rs.md](master_budget/master_budget_execution.rs.md), [mod.rs.md](master_budget/operating/mod.rs.md), [mod.rs.md](master_budget/reconciliation/mod.rs.md).

# Integration

```text
qualified component plans and explicit FX/period assumptions
   ↓
master budget module surface
   ↓
projected statements and management review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible master budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy master budget M1 rev2 references components C1 rev1 and C2 rev3; review and actual outcomes absent. Compare current and future facade read metadata with both component versions and no implied approval or posted values.


Apply [F](../BUDGETING-ACCEPTANCE-154.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/master_budget.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/master_budget/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:801`). The current flat module remains the single active implementation. Current source SHA-256: `3c068e5bf52c2988a7a743d9d6586f56716402d868c902ac17cc3425b5dce98c`, predecessor design SHA-256: `4ccb5731b1b8d4fddb234bdbee52b2124dd537f36484c20a3d44f56ba8036c38`. The current owner contract describes: Consolidate qualified components at common cut and valuation basis, net out only documented overlap.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `master_budget.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `prepare` (L61), `create_budget` (L79), `monitor` (L135), `analyze` (L152), `detailed_variance` (L232), `forecast` (L309), `rolling_forecast` (L386).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
master_budget flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`master_budget.rs.md`](master_budget/master_budget.rs.md) (SHA-256 `1a510dbde76d1009d3e70a9f58820f5f7eb0650cdd7d718f376b6beaf7b7fea5`).
- [`master_budget_definition.rs.md`](master_budget/master_budget_definition.rs.md) (SHA-256 `c5840d2d404026300e1beede4b3035db5a2e24398fe20874c8f3dc02f8533464`).
- [`component_budget.rs.md`](master_budget/component_budget.rs.md) (SHA-256 `36f26c77e3e873688fb2b7d9748f79f02e6a1e7565106efc966638ab41eca303`).
- [`component_registry.rs.md`](master_budget/component_registry.rs.md) (SHA-256 `27d206b8ca4d304186d41d07ab6b55900f111e7be479df6efa922c6b959ef7ae`).
- [`component_dependency.rs.md`](master_budget/component_dependency.rs.md) (SHA-256 `936cf9d1b9f5dbdba284cd50f6581a8ac5190c061defb0adc12fb59c5894bf61`).
- [`budget_dependency_graph.rs.md`](master_budget/budget_dependency_graph.rs.md) (SHA-256 `3e8cb161a68610267e0d7e228d768d771660ec2c7079ef2891234ba5e12fbda7`).
- [`dependency_cycle_detection.rs.md`](master_budget/dependency_cycle_detection.rs.md) (SHA-256 `18a2b86f8443004df1ce1514a5ccf843490824ef25bead9a94801c782ab5a1dd`).
- [`master_budget_execution.rs.md`](master_budget/master_budget_execution.rs.md) (SHA-256 `d07974ab354636f09d155e08e13e5f29d2147ec47fcba3f777847e2d2d6c74c1`).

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

**Proposed EXT142-FACADE-4738 (NotRun).** Compare the pinned `prepare` declaration at source line 61 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_prepared_summary_walks_from_revenue_to_ebitda`, `an_account_without_an_actual_is_measured_at_ninety_five_percent_of_budget`, `a_budget_inside_five_percent_is_on_track`, `a_variance_against_a_nil_budget_is_nil_rather_than_a_division`, `a_line_more_than_ten_percent_out_is_lifted_out_as_significant`, `an_underspend_is_favourable_and_the_net_reports_it_as_negative`, `a_forecast_grows_the_sum_of_the_history_by_the_default_rate`, `a_seasonal_factor_lands_on_the_quarter_its_period_falls_in`, `the_rolling_forecast_bends_revenue_and_expenses_in_opposite_directions`, `a_rolling_forecast_without_a_date_is_refused_rather_than_dated_by_the_clock` No source migration, build, or runtime acceptance was performed.
