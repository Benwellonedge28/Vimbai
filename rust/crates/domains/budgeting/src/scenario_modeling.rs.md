# scenario_modeling.rs design contract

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
