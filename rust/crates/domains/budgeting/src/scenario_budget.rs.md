# scenario_budget.rs design contract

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
