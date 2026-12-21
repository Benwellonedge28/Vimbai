<!-- Src Estimation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `estimation_diagnostics.rs`, `estimator_bias.rs`, `estimator_variance.rs`, `expectation_maximisation.rs`, `generalised_least_squares.rs`, `interval_estimation.rs`, `least_squares.rs`, `maximum_a_posteriori.rs`, `maximum_likelihood.rs`, `method_of_moments.rs`, `point_estimation.rs`, `robust_estimation.rs`, `shrinkage.rs`, `unbiased_estimation.rs`, `weighted_least_squares.rs`. The pinned owner design declares `src/estimation/mod.rs` at line 748.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`estimation_diagnostics`, `estimator_bias`, `estimator_variance`, `expectation_maximisation`, `generalised_least_squares`, `interval_estimation`, `least_squares`, `maximum_a_posteriori`, `maximum_likelihood`, `method_of_moments`, `point_estimation`, `robust_estimation`, `shrinkage`, `unbiased_estimation`, `weighted_least_squares`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `estimation_diagnostics.rs`, `estimator_bias.rs`, `estimator_variance.rs`, `expectation_maximisation.rs`, `generalised_least_squares.rs`, `interval_estimation.rs`, `least_squares.rs`, `maximum_a_posteriori.rs`, `maximum_likelihood.rs`, `method_of_moments.rs`, `point_estimation.rs`, `robust_estimation.rs`, `shrinkage.rs`, `unbiased_estimation.rs`, `weighted_least_squares.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified inputs and approved statistical method
   ↓
Src Estimation interface composition
   ↓
Estimate results
~~~

# Scalability

No semantic limit is imposed on legitimate estimation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `estimate_ref`, `parameter`, `method`, `uncertainty`, `status`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Dependence, designed inference and qualifications (NotRun). Given a qualified approved paired synthetic sample with one missing counterpart, disclose three complete pairs out of four and preserve the original sample. Report applicable tie/degree-of-freedom method and uncertainty rather than assuming complete coverage or claiming a causal effect. A p-value is not probability the null is true. For this module, compare closure over `estimation_diagnostics.rs`, `estimator_bias.rs`, `estimator_variance.rs`, `expectation_maximisation.rs`, `generalised_least_squares.rs`, `interval_estimation.rs`, `least_squares.rs`, `maximum_a_posteriori.rs`, `maximum_likelihood.rs`, `method_of_moments.rs`, `point_estimation.rs`, `robust_estimation.rs`, `shrinkage.rs`, `unbiased_estimation.rs`, `weighted_least_squares.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
