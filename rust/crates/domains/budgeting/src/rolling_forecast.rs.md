# rolling_forecast.rs design contract

**Contract:** TRUST7-066 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/rolling_forecast.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind assumptions, horizon and verified actual cut; snapshot new estimate without rewriting actuals.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ForecastCutIncomplete prevents qualified output. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-066-A1

Missing month distinguished from known zero month. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Forecast actual coverage and undefined ratios

### Ownership

This file owns variance projection and comparison coverage.

### Does not own

This file does not own producing ledger actuals, changing approved budgets, or booking unsupported receipts.

### Invariants

Legacy update_actual accepts caller values and rewrites period fields; keep compatibility while a qualified variance requires independently verified actuals tied to the same dimension and period. Publish absolute variance when comparable. If approved baseline is zero, the relative ratio is undefined, not measured zero. Unverified actuals remain separate from the verified numerator.

### Integration

~~~text
Frozen forecast edition and qualified actual snapshots
   ↓
Forecast actual coverage and undefined ratios
   ↓
Planning and management reporting
~~~

### Scalability

Page comparable dimension rows and disclose incomplete coverage before totals.

### Determinism

Pin amount, direction and denominator policy, period and source cutoff before computing.

### Resource safety

Use exact Money; do not combine currencies or overwrite original forecast periods.

### Errors

ActualUnverified, DimensionMismatch and RelativeVarianceUndefined remain distinct.

### Serialization

Forecast/revision, period and dimension IDs, exact actual/baseline/difference, nullable ratio and reason.

### Testing

**Proposed; NotRun.** USD 0 approved baseline and USD 15 verified actual gives USD 15 absolute variance and undefined relative variance. An additional USD 5 local entry cannot change that verified result.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the rolling forecast module surface contract for Budgeting `rolling_forecast`. The planned target `src/rolling_forecast/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1824.

The future planned module rust/crates/domains/budgeting/src/rolling_forecast/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1824.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `actual_incorporation.rs`, `forecast_baseline_comparison.rs`, `incremental_forecast_refresh.rs`, `period_append.rs`, `period_expiry.rs`, `remaining_period_projection.rs`, `rolling_forecast.rs`, `rolling_forecast_definition.rs`, `rolling_forecast_evidence.rs`, `rolling_forecast_history.rs`, `rolling_frequency.rs`, `rolling_horizon.rs`, `rolling_period.rs`, `rolling_policy.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](rolling_forecast.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Preserve forecast edition and explicit as-of cut in historical summaries, separating projected records from supplied observed results. Existing flat module remains sole implementation root until reviewed atomic cutover with stable public names and response semantics. Direct child designs (not source): [actual_incorporation.rs.md](rolling_forecast/actual_incorporation.rs.md), [forecast_baseline_comparison.rs.md](rolling_forecast/forecast_baseline_comparison.rs.md), [incremental_forecast_refresh.rs.md](rolling_forecast/incremental_forecast_refresh.rs.md), [period_append.rs.md](rolling_forecast/period_append.rs.md), [period_expiry.rs.md](rolling_forecast/period_expiry.rs.md), [remaining_period_projection.rs.md](rolling_forecast/remaining_period_projection.rs.md), [rolling_forecast.rs.md](rolling_forecast/rolling_forecast.rs.md), [rolling_forecast_definition.rs.md](rolling_forecast/rolling_forecast_definition.rs.md), [rolling_forecast_evidence.rs.md](rolling_forecast/rolling_forecast_evidence.rs.md), [rolling_forecast_history.rs.md](rolling_forecast/rolling_forecast_history.rs.md), [rolling_frequency.rs.md](rolling_forecast/rolling_frequency.rs.md), [rolling_horizon.rs.md](rolling_forecast/rolling_horizon.rs.md), [rolling_period.rs.md](rolling_forecast/rolling_period.rs.md), [rolling_policy.rs.md](rolling_forecast/rolling_policy.rs.md).

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
rolling forecast module surface
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible rolling forecast module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Forecast F1 cut C1 remains historical when F2 cut C2 arrives; observed result absent. Verify flat/planned response descriptors preserve F1/C1 and F2/C2 separately and observed result missing, with no budget/ledger effect.


Apply [E](../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
