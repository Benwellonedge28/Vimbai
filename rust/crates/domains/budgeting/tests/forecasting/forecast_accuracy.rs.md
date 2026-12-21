# Ownership

This file owns the forecast accuracy verification fixture for Budgeting `tests/forecasting`. The planned target `tests/forecasting/forecast_accuracy.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3445.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Use an isolated scoped fixture for forecast accuracy. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Measure forecast error only where matching verified actuals and comparable forecasts are both present, retaining counts for assessed and excluded cells.

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
forecast accuracy
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible forecast accuracy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For projected USD10/USD20 and observed exact USD8/missing, assess first absolute error USD2, omit second error, and declare one assessed of two rather than silently comparing USD20 to zero.

Shared acceptance context: Apply [E](../../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
