<!-- Budgeting minimum service constraint contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the minimum service constraint contract for Budgeting `optimisation`. The planned target `src/optimisation/minimum_service_constraint.rs` appears in the pinned master at source line 2083.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Keep minimum service constraint attached to the named optimisation record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
approved scenario inputs and pure calculation owners
   ↓
Budgeting minimum service constraint contract
   ↓
budget projections and decision review
~~~

# Scalability

No semantic limit is imposed on eligible minimum service constraint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A fixed-budget forecast is USD 100 with no confidence evidence. Report point estimate and IntervalUnavailable, not ±10%. Reject a cyclic scenario plan before evaluating any node. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped minimum service constraint evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
