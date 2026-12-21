<!-- Weighted population estimate scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the weighted population estimate contract for Statistics `survey`. The pinned owner design declares `src/survey/weighted_population_estimate.rs` at line 1228.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Preserve design coverage and aggregate limits. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate survey data and weights
   ↓
Weighted population estimate scoped evidence
   ↓
Design-aware survey estimates
~~~

# Scalability

No semantic limit is imposed on legitimate survey data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `survey_ref`, `cohort_ref`, `weights`, `design`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For source records 2 and 5 with expansion weights 10 and 20, qualified total is 120 and covered weight 30. An unavailable second record cannot contribute via fabricated 0.
