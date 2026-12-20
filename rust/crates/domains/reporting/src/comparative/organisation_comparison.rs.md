<!-- Reporting organisation comparison contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the organisation comparison contract for Reporting `comparative`. The planned target `src/comparative/organisation_comparison.rs` appears in the pinned master at source line 2111.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Preserve organisation comparison with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero

# Integration

~~~text
qualified and versioned metric values
   ↓
Reporting organisation comparison contract
   ↓
report comparison and review
~~~

# Scalability

No semantic limit is imposed on eligible organisation comparison work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances. Check the organisation comparison boundary against the named owner proof.
