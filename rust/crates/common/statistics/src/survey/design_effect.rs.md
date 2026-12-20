<!-- Design effect scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the design effect contract for Statistics `survey`. The pinned owner design declares `src/survey/design_effect.rs` at line 1227.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Use declared comparator and estimator basis. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate survey data and weights
   ↓
Design effect scoped evidence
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

**Proposed; NotRun.** Declare repeated-study variance 12 and reference variance 4 on comparable basis. Design effect is 3; missing reference variance blocks qualification and measured zero reference variance is a separate invalid denominator.
