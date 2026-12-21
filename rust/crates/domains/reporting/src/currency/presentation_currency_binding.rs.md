<!-- Reporting presentation currency binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the presentation currency binding contract for Reporting `currency`. The planned target `src/currency/presentation_currency_binding.rs` appears in the pinned master at source line 2436.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Preserve presentation currency binding with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero.

# Integration

~~~text
qualified and versioned metric values
   ↓
Reporting presentation currency binding contract
   ↓
report comparison and review
~~~

# Scalability

No semantic limit is imposed on eligible presentation currency binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances. Verify the presentation currency binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
