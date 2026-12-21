<!-- Src Distributions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cumulative.rs`, `density.rs`, `distribution.rs`, `distribution_moments.rs`, `distribution_parameters.rs`, `distribution_support.rs`, `distribution_validation.rs`, `inverse_cumulative.rs`, `log_probability.rs`, `mass.rs`, `survival_function.rs`. The pinned owner design declares `src/distributions/mod.rs` at line 625.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`cumulative`, `density`, `distribution`, `distribution_moments`, `distribution_parameters`, `distribution_support`, `distribution_validation`, `inverse_cumulative`, `log_probability`, `mass`, `survival_function`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `cumulative.rs`, `density.rs`, `distribution.rs`, `distribution_moments.rs`, `distribution_parameters.rs`, `distribution_support.rs`, `distribution_validation.rs`, `inverse_cumulative.rs`, `log_probability.rs`, `mass.rs`, `survival_function.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified statistical parameter sets
   ↓
Src Distributions interface composition
   ↓
Distribution evaluations
~~~

# Scalability

No semantic limit is imposed on legitimate distributions data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by dataset edition, approved weighting/rank rule and stable observation tie order. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use approved statistical numerical libraries, bounded streaming reductions, and no lossy or unsupported fallback.

# Errors

Use typed EmptySample / UndefinedMoment / InvalidParameter / InsufficientCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `distribution_ref`, `parameters`, `support`, `operation`, `exactness`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Exact descriptive results and distribution domains (NotRun). For eligible [1,3,5] of the same unit, mean and median are 3, sample variance 4 and population variance 8/3, with the latter superscript unit and exactness/status represented. An empty series is undefined. A Bernoulli p outside [0,1] is rejected rather than clipped. An approximate tail result cannot claim exact completeness or accuracy. For this module, compare closure over `cumulative.rs`, `density.rs`, `distribution.rs`, `distribution_moments.rs`, `distribution_parameters.rs`, `distribution_support.rs`, `distribution_validation.rs`, `inverse_cumulative.rs`, `log_probability.rs`, `mass.rs`, `survival_function.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
