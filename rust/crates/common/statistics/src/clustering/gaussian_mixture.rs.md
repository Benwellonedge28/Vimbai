<!-- Gaussian mixture scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the gaussian mixture contract for Statistics `clustering`. The pinned owner design declares `src/clustering/gaussian_mixture.rs` at line 1005.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Check component covariance, regularization and convergence rather than certainty. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate or synthetic feature datasets
   ↓
Gaussian mixture scoped evidence
   ↓
Descriptive group model outputs
~~~

# Scalability

No semantic limit is imposed on legitimate clustering data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `metric`, `fit_ref`, `scale`, `assignment`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For one component with mean 0 and variance 1, two equal observations give identical membership evidence. Fitting with an explicitly invalid covariance reports failed estimation, not normalized confidence.
