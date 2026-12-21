# Ownership

This file owns the forecast execution verification fixture for Budgeting `tests/forecasting`. The planned target `tests/forecasting/forecast_execution.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3443.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Use an isolated scoped fixture for forecast execution. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Record the request's scenario, assessment interval and evidence versions separately from computed outputs; a short run cannot qualify the entire forecast.

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
forecast execution
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible forecast execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Execute two explicitly scoped periods and interrupt before second result. Preserve first projection as partial, then resume exact version and compare both final results with a clean serial run.

Shared acceptance context: Apply [E](../../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
