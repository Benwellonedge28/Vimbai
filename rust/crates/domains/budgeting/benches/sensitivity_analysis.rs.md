# Ownership

This file owns the sensitivity analysis contract for Budgeting `benches`. The planned target `benches/sensitivity_analysis.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at pinned source line 3536.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Verifiable scope and exact coverage precede performance comparison; record cold/warm measurements, budgets and partial work without implying production qualification. Benchmark sensitivity analysis in bounded synthetic cold/warm runs, requiring identical qualified output before comparing performance.

Measure recomputation against explicitly matched baseline, shock scope and exact output comparability while recording the original baseline unchanged.

# Integration

```text
owned deterministic workload fixtures
   ↓
sensitivity analysis
   ↓
performance qualification
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible sensitivity analysis work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Scope`, `Revision`, `RecordCount`, `PeakMemory`, `Budget`, `ResultStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Apply a documented plus-2-percentage-point shock to test 10%, expecting 12%. A replay returning 10.2% under relative semantics fails before recording timing.

Shared acceptance context: Apply [W](../BUDGETING-ACCEPTANCE-154.md#w) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
