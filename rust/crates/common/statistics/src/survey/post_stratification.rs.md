<!-- Post stratification scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the post stratification contract for Statistics `survey`. The pinned owner design declares `src/survey/post_stratification.rs` at line 1230.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Use externally qualified strata totals and explicit unmatched scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate survey data and weights
   ↓
Post stratification scoped evidence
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

**Proposed; NotRun.** Two strata have population totals 20 and 80 and sample means 2 and 4. Weighted post-stratified mean is 3.6, not unweighted 3; absent stratum observation remains incomplete.
