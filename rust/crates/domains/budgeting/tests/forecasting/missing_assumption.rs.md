# Ownership

This file owns the missing assumption verification fixture for Budgeting `tests/forecasting`. The planned target `tests/forecasting/missing_assumption.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3446.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Use an isolated scoped fixture for missing assumption. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Required financial assumptions cannot be replaced by current market defaults or zero without owner qualification.

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
missing assumption
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible missing assumption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Request forecast for USD100 with missing inflation basis. Require unresolved result instead of assumed zero growth; supply an explicit approved zero factor and allow qualified USD100.

Shared acceptance context: Apply [E](../../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
