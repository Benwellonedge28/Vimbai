# scenario_budget.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One budget three ways.

| Rule | Where it is tested |
| --- | --- |
| The caller says how far sales and costs move in the bad and the good case. The costs moved a tenth for everybody until 2026-12-27 | `sales_and_costs_move_as_far_as_the_caller_says`, `costs_that_stay_make_a_bad_year_a_loss` |
| Costs nobody spoke of are named, and that case has no profit | `costs_nobody_spoke_of_are_named_and_not_guessed` |
| The risk is medium when the cases are further apart than the planned profit | `cases_close_together_are_a_low_risk` |
| Without sales there is no margin | `without_sales_there_is_no_margin` |
| Every digit is kept | `a_long_amount_keeps_every_digit` |
| A figure that cannot be is refused | `a_figure_that_cannot_be_is_refused` |

**Contract:** TRUST8-055 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin parent plan, scenario ID, assumption revision and scope before publishing derived forecast.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ScenarioParentStale retains prior baseline. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-055-A1

Moving price in scenario A leaves base plan and scenario B unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Legacy scenario expense multipliers and qualified projection

### Ownership

This file owns Worst/likely/best projections for one Book and scenario edition using explicit revenue and expense assumptions.

### Does not own

This file does not own Actual financial statements, approval, release or accounting postings.

### Invariants

Pinned analyze_scenarios uses expense factors 0.9 and 1.1 independent of requested revenue multipliers. Preserve legacy presentation, but do not silently carry those defaults to the evidence-qualified result.

### Integration

~~~text
Budgeting assumptions and exact Money inputs
   ↓
Legacy scenario expense multipliers and qualified projection
   ↓
Versioned scenario report reader
~~~

### Scalability

Bound number of compared scenarios and decimal costs at admission

### Determinism

Freeze input edition, labels and rounding; compare only equal basis/currency

### Resource safety

Missing or invalid factor fails the qualified scenario without publishing a partial edition

### Errors

MissingAssumption, IncompatibleBasis, or ResourceLimit; no changes to booked amounts

### Serialization

Store exact factors and scenario basis as versioned data separate from legacy risk label

### Testing

**Proposed; NotRun.** USD100 revenue and USD60 expenses, revenue factors 0.8 and 1.2 give projected legacy profits USD26, USD40, USD54 across worst/likely/best; a missing expense factor in a qualified request leaves that projection unresolved.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the scenario budget module surface contract for Budgeting `scenario_budget`. The planned target `src/scenario_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at corrected source line 1849 (original archive line 1874 refers to the separate scenario_analysis root).

The future planned module rust/crates/domains/budgeting/src/scenario_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1849.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared direct child interfaces: `profiles/`, `results/`, `scenario_assumption_set.rs`, `scenario_budget.rs`, `scenario_budget_baseline.rs`, `scenario_budget_comparison.rs`, `scenario_budget_definition.rs`, `scenario_budget_execution.rs`, `scenario_budget_line.rs`. Separate sibling scenario_analysis dependencies: `src/scenario_analysis/scenario_analysis.rs`, `src/scenario_analysis/scenario_analysis_context.rs`, `src/scenario_analysis/scenario_analysis_evidence.rs`, `src/scenario_analysis/scenario_analysis_request.rs`, `src/scenario_analysis/scenario_comparison.rs`, `src/scenario_analysis/scenario_constraint_violation.rs`, `src/scenario_analysis/scenario_difference.rs`, `src/scenario_analysis/scenario_explanation.rs`, `src/scenario_analysis/scenario_feasibility.rs`, `src/scenario_analysis/scenario_metric.rs`, `src/scenario_analysis/scenario_outcome.rs`, `src/scenario_analysis/scenario_ranking_policy.rs`, `src/scenario_analysis/scenario_tradeoff.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](scenario_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The pinned owner design separates scenario_budget and scenario_analysis. Preserve the existing flat scenario_budget.rs and its registered companion as the only active implementation root until an independently reviewed compatibility-tested atomic migration. The nine exact direct child contracts listed below belong to the planned scenario_budget surface. The thirteen relocated scenario_analysis contracts are separate owner-local sibling dependencies, not scenario_budget exports; keep them linked by exact sibling paths rather than treating them as duplicate children. Preserve public imports and legacy response evidence until migration. Scenario plans and forecasts remain distinct from actual records; shared mathematical owners and independently qualified result metadata remain separate. No Rust file, business mutation, or external action is introduced by these design references. Direct child designs (not source): [mod.rs.md](scenario_budget/profiles/mod.rs.md), [mod.rs.md](scenario_budget/results/mod.rs.md), [scenario_assumption_set.rs.md](scenario_budget/scenario_assumption_set.rs.md), [scenario_budget.rs.md](scenario_budget/scenario_budget.rs.md), [scenario_budget_baseline.rs.md](scenario_budget/scenario_budget_baseline.rs.md), [scenario_budget_comparison.rs.md](scenario_budget/scenario_budget_comparison.rs.md), [scenario_budget_definition.rs.md](scenario_budget/scenario_budget_definition.rs.md), [scenario_budget_execution.rs.md](scenario_budget/scenario_budget_execution.rs.md), [scenario_budget_line.rs.md](scenario_budget/scenario_budget_line.rs.md).

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
scenario budget module surface
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible scenario budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert review fixture contains baseline B1, scenario S2, observed document quantity O1 and supplied analysis artifact A3. Inspect the planned facade manifest: exactly nine direct children and thirteen separately referenced scenario_analysis contracts at their corrected sibling paths. Assert no repeated direct child; nested scenario_budget/results/scenario_difference and sibling scenario_analysis/scenario_difference remain distinct contracts. With unchanged flat source, existing caller import names and response metadata are unchanged; proposal and observed records remain individually labelled and no actual budget mutation or posting is produced. NotRun: require an independently qualified compatibility test before any future atomic source migration.


Apply [E](../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/scenario_budget.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/scenario_budget/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1849`). The current flat module remains the single active implementation. Current source SHA-256: `3a5b73b3ec2f53f246d32ee57fbd31975a823e88d4a7ad83411e5db6cdc25cd8`, predecessor design SHA-256: `663a7ff31902b168bfbe795cee0a0a25d2e6c1b158e331df48202f08cfd5f656`. The current owner contract describes: Pin parent plan, scenario ID, assumption revision and scope before publishing derived forecast.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `scenario_budget.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `ScenarioBudgetRequest` (L45), `ScenarioResult` (L54), `ScenarioBudgetOutput` (L63), `analyze_scenarios` (L88), `scenario_budget_from_json` (L129).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
scenario_budget flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`scenario_budget.rs.md`](scenario_budget/scenario_budget.rs.md) (SHA-256 `2de26bf1753560a4817f3dad36d2d3410b8c9808a1e929ca327c9b9c30fc4387`).
- [`scenario_budget_definition.rs.md`](scenario_budget/scenario_budget_definition.rs.md) (SHA-256 `b93c89ef2ccf9894c6785f1abfe8809c0378c815ef361596a355f5030e38ee44`).
- [`scenario_budget_baseline.rs.md`](scenario_budget/scenario_budget_baseline.rs.md) (SHA-256 `731d11fa52bbcbb3c87a21d1fb8818e03a5d0231eb2d53fad0fcc08640bb16c0`).
- [`scenario_assumption_set.rs.md`](scenario_budget/scenario_assumption_set.rs.md) (SHA-256 `d2265e3910d7aaac72eff847eb46b5afd714d7e7232963e3a7cde9fc1a653183`).
- [`scenario_budget_line.rs.md`](scenario_budget/scenario_budget_line.rs.md) (SHA-256 `7b211fe39a6738f85f5a7665763e7fe263ca811d53b8b5bdf2e485e5fd352e7c`).
- [`scenario_budget_execution.rs.md`](scenario_budget/scenario_budget_execution.rs.md) (SHA-256 `90fa84b58fabc7aa5b6bbb3cacb56eca885f3fb19b72fbf64900d835ea798ec4`).
- [`scenario_budget_comparison.rs.md`](scenario_budget/scenario_budget_comparison.rs.md) (SHA-256 `1b17da7a09b50486021465edd04046082ad17df040785326b479201cb0aa24f6`).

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

**Proposed EXT142-FACADE-4783 (NotRun).** Compare the pinned `ScenarioBudgetRequest` declaration at source line 45 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `revenue_flexes_but_expenses_do_not`, `most_likely_mirrors_the_base`, `margins_are_percentages_rounded_to_two_places`, `zero_revenue_never_divides`, `wide_spread_is_medium_risk`, `narrow_spread_is_low_risk`, `a_budget_past_double_precision_flexes_exactly`, `the_door_reads_the_published_shape` No source migration, build, or runtime acceptance was performed.
