# Ownership

This file owns the deterministic execution verification fixture for Budgeting `tests/scenarios`. The planned target `tests/scenarios/deterministic_execution.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3457.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Use an isolated scoped fixture for deterministic execution. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

For fixed scope, model version, authorized inputs and canonical order, serialize equivalent scenario outputs independent of calculation partitioning.

# Integration

```text
approved scenario inputs and pure calculation owners
   ↓
deterministic execution
   ↓
budget projections and decision review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible deterministic execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compute two synthetic forecast rows sequentially and in two disjoint worker partitions; compare stable row identities and exact totals. Change assumption revision only and require distinct provenance even if values happen to match.

Shared acceptance context: Apply [E](../../BUDGETING-ACCEPTANCE-154.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
