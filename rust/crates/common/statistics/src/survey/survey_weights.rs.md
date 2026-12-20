<!-- Survey weights scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the survey weights contract for Statistics `survey`. The pinned owner design declares `src/survey/survey_weights.rs` at line 1226.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Keep original and adjusted scope/vintage separately. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate survey data and weights
   ↓
Survey weights scoped evidence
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

**Proposed; NotRun.** Two observations value 3 and 9 have weights 1 and 2. Weighted mean is 7; total denominator is 3. Negative weights under the nonnegative convention are explicit validation failure.
