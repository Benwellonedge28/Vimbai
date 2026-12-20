<!-- Src Temporal Comparisons module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named comparisons module interfaces, including `corresponding_period.rs`, `custom_comparison.rs`, `inception_to_date.rs`, `previous_period.rs`, `rolling_comparison.rs`, `year_to_date.rs`. The pinned owner design declares `src/temporal/comparisons/mod.rs` at line 867.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Expose only declared child interfaces: `corresponding_period.rs`, `custom_comparison.rs`, `inception_to_date.rs`, `previous_period.rs`, `rolling_comparison.rs`, `year_to_date.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `corresponding_period.rs`, `custom_comparison.rs`, `inception_to_date.rs`, `previous_period.rs`, `rolling_comparison.rs`, `year_to_date.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified and versioned metric values
   ↓
Src Temporal Comparisons module boundary
   ↓
report comparison and review
~~~

# Scalability

No semantic limit is imposed on eligible temporal / comparisons module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances. In a synthetic composition fixture, import each previously qualified child (`corresponding_period.rs`, `custom_comparison.rs`, `inception_to_date.rs`, `previous_period.rs`, `rolling_comparison.rs`, `year_to_date.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
