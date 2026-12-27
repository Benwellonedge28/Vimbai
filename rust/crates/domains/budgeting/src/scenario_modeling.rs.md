# scenario_modeling.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Scenarios made of named figures, and rules that change them.

| Rule | Where it is tested |
| --- | --- |
| Sales grow for every whole month, and the days left over take their part of a month | `a_revenue_projection_compounds_over_the_months_between_the_dates`, `days_left_over_take_their_part_of_a_month` |
| What a type cannot do without is refused by name. Sales started at 100,000 and grew by 5 percent until 2026-12-27 | `what_a_type_cannot_do_without_is_refused_and_not_guessed` |
| A word counts for nothing in a sum; digits that cannot be read are refused | `what_a_type_cannot_do_without_is_refused_and_not_guessed` |
| A what-if names each figure that changed and by how much. It was a fixed split of the difference until 2026-12-27 | `a_what_if_records_both_outcomes_and_what_each_figure_did` |
| Every condition of a rule has to hold | `every_condition_must_hold_for_a_rule_to_fire` |
| A comparison names the best and the worst | `a_comparison_names_the_best_and_the_worst_of_what_it_was_given` |

**Contract:** TRUST7-068 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_modeling.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate versioned what-if result with explicit inputs and dependency bounds only, never journal impact.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ScenarioDependencyUnknown prevents qualified compare. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-068-A1

Changing input assumption produces new estimate, not an actual posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Scenario outputs separate modeled point and qualified uncertainty

### Ownership

This file owns what-if scenario graph and explicit projection coverage.

### Does not own

This file does not own base forecast approval, accounting posting, or arbitrary real-world confidence bounds.

### Invariants

Legacy what_if produces scenario results for configured rules; qualified graph resolves dependencies and refuses cyclic evaluation before producing values. Point output without qualified distribution remains point-only. Comparison must pin basis and inputs so changes in assumptions create a new version rather than revise a published baseline.

### Integration

~~~text
Versioned scenario graph and approved forecast inputs
   ↓
Scenario outputs separate modeled point and qualified uncertainty
   ↓
Budget comparison and management review
~~~

### Scalability

Validate graph and paginate exhaustive dependency evidence before evaluation.

### Determinism

Freeze graph, ordering, forecast cut and uncertainty method; no fabricated intervals.

### Resource safety

Keep projections non-operative and reject incompatible input units before running.

### Errors

ScenarioCycle, IntervalUnavailable, BasisMismatch.

### Serialization

Scenario/edition, input references, exact point, optional interval and coverage reason.

### Testing

**Proposed; NotRun.** USD 100 point without interval evidence stays point-only. A cycle yields no calculated scenario and cannot change an approved budget.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the scenario modeling module surface contract for Budgeting `scenario_modeling`. The planned target `src/scenario_modeling/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1898.

The future planned module rust/crates/domains/budgeting/src/scenario_modeling/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1898.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `execution/`, `expressions/`, `model_context.rs`, `model_definition.rs`, `model_input.rs`, `model_output.rs`, `model_registry.rs`, `model_version.rs`, `rules/`, `scenario_model.rs`, `variables/`, `what_if/`. Importing them does not authorize a mutation. Keep the [existing flat module](scenario_modeling.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Model descriptors retain supplied assumption-set and scenario references/version separately from reported outcomes; do not execute model formulas or make actual financial predictions. Preserve flat source as sole implementation owner until compatibility-tested migration. Direct child designs (not source): [mod.rs.md](scenario_modeling/execution/mod.rs.md), [mod.rs.md](scenario_modeling/expressions/mod.rs.md), [model_context.rs.md](scenario_modeling/model_context.rs.md), [model_definition.rs.md](scenario_modeling/model_definition.rs.md), [model_input.rs.md](scenario_modeling/model_input.rs.md), [model_output.rs.md](scenario_modeling/model_output.rs.md), [model_registry.rs.md](scenario_modeling/model_registry.rs.md), [model_version.rs.md](scenario_modeling/model_version.rs.md), [mod.rs.md](scenario_modeling/rules/mod.rs.md), [scenario_model.rs.md](scenario_modeling/scenario_model.rs.md), [mod.rs.md](scenario_modeling/variables/mod.rs.md), [mod.rs.md](scenario_modeling/what_if/mod.rs.md).

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
scenario modeling module surface
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible scenario modeling module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy scenario-model M1 rev2 references assumption A3 and hypothetical scenario S4, no outcome. Compare current and future facade descriptor shape, retain M1/A3/S4 and hypothetical status, no actuals or posting.


Apply [E](../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/scenario_modeling.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/scenario_modeling/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1898`). The current flat module remains the single active implementation. Current source SHA-256: `d6b2fd437349ad8b97404e907674f17faffa3a4068e97873a1957ac00dfc6032`, predecessor design SHA-256: `39c99989b533e9e2cc6e590f806a12c2df7dc479d306c4028fde9626985d3e4b`. The current owner contract describes: Generate versioned what-if result with explicit inputs and dependency bounds only, never journal impact.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `scenario_modeling.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `open_model_scenario` (L311), `list_model_scenarios` (L357), `get_scenario` (L375), `update_scenario` (L403), `delete_scenario` (L418), `create_rule` (L429), `list_rules` (L470), `get_rule` (L501), `update_rule` (L510), `delete_rule` (L530), `what_if` (L541), `get_what_if` (L613), `list_what_if` (L626), `sweep` (L642), `compare_model_scenarios` (L773).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
scenario_modeling flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`scenario_model.rs.md`](scenario_modeling/scenario_model.rs.md) (SHA-256 `6a17a7ea834cbb90e1c66adac8de81f7823e4f34ccabe4eca304d34c76338676`).
- [`model_definition.rs.md`](scenario_modeling/model_definition.rs.md) (SHA-256 `aa256ba0a8cef3dc0e8f3821791b3cc5fbfc924a7eaf6863573e7c143fc517f8`).
- [`model_registry.rs.md`](scenario_modeling/model_registry.rs.md) (SHA-256 `1ce6b619df59bba58b7f58e6dddb28e9ee05dc39105a3735895795f5152eed7e`).
- [`model_version.rs.md`](scenario_modeling/model_version.rs.md) (SHA-256 `4f9e09be7f7247b1d0865215c8d319481398cb8c9adb1e048327c53c6ce29d6e`).
- [`model_context.rs.md`](scenario_modeling/model_context.rs.md) (SHA-256 `2eae6cad41a4c939c2881598b20261a3208393946215067827d8afddc08106fc`).
- [`model_input.rs.md`](scenario_modeling/model_input.rs.md) (SHA-256 `aaa8284a182fa5609b0f2ba917f002cc5d5e8ab71455bd9b0e4a38fdf6056041`).
- [`model_output.rs.md`](scenario_modeling/model_output.rs.md) (SHA-256 `8695311063314229e60f4a7d97472c74bf37fd0830abaa409553eefe8fd14fd8`).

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

**Proposed EXT142-FACADE-4797 (NotRun).** Compare the pinned `open_model_scenario` declaration at source line 311 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_budget_forecast_adds_its_variables_up`, `a_revenue_projection_compounds_over_the_months_between_the_dates`, `an_expense_simulation_adds_only_the_variables_named_for_expenses`, `a_cash_flow_nets_inflows_against_outflows_and_a_profitability_subtracts_costs`, `a_rule_adjusts_scales_bends_or_overwrites_what_it_targets`, `a_rule_stays_its_hand_when_a_condition_on_an_absent_field_is_asked`, `every_condition_must_hold_for_a_rule_to_fire`, `a_between_condition_reads_its_two_bounds`, `a_contains_condition_reads_text`, `a_what_if_records_both_outcomes_and_their_split_across_the_three_accounts`, `a_what_if_over_a_variable_that_is_not_there_leaves_the_figures_alone`, `a_sweep_walks_the_span_and_reports_where_the_outcome_moves_fastest`, `a_sweep_of_a_variable_the_scenario_does_not_carry_is_a_miss`, `a_comparison_names_the_best_and_the_worst_of_what_it_was_given`, `a_rule_worth_keeping_needs_a_condition_and_an_action`, `a_scenario_naming_a_rule_the_caller_does_not_hold_is_refused`, `a_status_the_service_does_not_know_is_refused_on_an_update`, `the_rule_listing_can_show_only_the_enabled_ones` No source migration, build, or runtime acceptance was performed.
