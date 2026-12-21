# Ownership

This file owns the currency comparison contract for Reporting `currency`. The planned target `src/currency/currency_comparison.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at pinned source line 2442.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Preserve currency comparison with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero.

Compare reports only under approved common currency and cutoff, with exact conversion evidence. Missing FX cannot default to numeric equality.

# Integration

```text
qualified and versioned metric values
   ↓
currency comparison
   ↓
report comparison and review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible currency comparison work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic rows both display 100 in USD and EUR. Without approved FX, preserve separate totals, refuse comparison as same currency and retain original amounts unchanged.

Original acceptance context: Apply [C](../../REPORTING-ACCEPTANCE-155.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
