<!-- Src Dimensions Operational composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dimensions operational module surface and declared child composition, including `counterparty_dimension.rs`, `location_dimension.rs`, `product_dimension.rs`, `project_dimension.rs`, `service_dimension.rs`. The pinned owner design declares `src/dimensions/operational/mod.rs` at line 768.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Expose only declared child interfaces: `counterparty_dimension.rs`, `location_dimension.rs`, `product_dimension.rs`, `project_dimension.rs`, `service_dimension.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `counterparty_dimension.rs`, `location_dimension.rs`, `product_dimension.rs`, `project_dimension.rs`, `service_dimension.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified and versioned metric values
   ↓
Src Dimensions Operational composition boundary
   ↓
report comparison and review
~~~

# Scalability

No semantic limit is imposed on eligible dimensions / operational module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances. Exercise the composition with the verified neighboring interfaces `counterparty_dimension.rs`, `location_dimension.rs`, `product_dimension.rs`, `project_dimension.rs`, `service_dimension.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
