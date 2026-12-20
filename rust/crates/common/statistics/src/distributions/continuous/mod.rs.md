<!-- Src Distributions Continuous interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `beta.rs`, `burr.rs`, `cauchy.rs`, `chi_squared.rs`, `exponential.rs`, `fisher_f.rs`, `gamma.rs`, `generalized_extreme_value.rs`, `generalized_pareto.rs`, `gompertz.rs`, `gumbel.rs`, `inverse_gamma.rs`, `inverse_gaussian.rs`, `laplace.rs`, `logistic.rs`, `lognormal.rs`, `normal.rs`, `pareto.rs`, `rayleigh.rs`, `student_t.rs`, `triangular.rs`, `uniform.rs`, `weibull.rs`. The pinned owner design declares `src/distributions/continuous/mod.rs` at line 653.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`beta`, `burr`, `cauchy`, `chi_squared`, `exponential`, `fisher_f`, `gamma`, `generalized_extreme_value`, `generalized_pareto`, `gompertz`, `gumbel`, `inverse_gamma`, `inverse_gaussian`, `laplace`, `logistic`, `lognormal`, `normal`, `pareto`, `rayleigh`, `student_t`, `triangular`, `uniform`, `weibull`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `beta.rs`, `burr.rs`, `cauchy.rs`, `chi_squared.rs`, `exponential.rs`, `fisher_f.rs`, `gamma.rs`, `generalized_extreme_value.rs`, `generalized_pareto.rs`, `gompertz.rs`, `gumbel.rs`, `inverse_gamma.rs`, `inverse_gaussian.rs`, `laplace.rs`, `logistic.rs`, `lognormal.rs`, `normal.rs`, `pareto.rs`, `rayleigh.rs`, `student_t.rs`, `triangular.rs`, `uniform.rs`, `weibull.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved numeric distribution parameters
   ↓
Src Distributions Continuous interface composition
   ↓
Continuous probability backends
~~~

# Scalability

No semantic limit is imposed on legitimate distributions/continuous data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by dataset edition, approved weighting/rank rule and stable observation tie order. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use approved statistical numerical libraries, bounded streaming reductions, and no lossy or unsupported fallback.

# Errors

Use typed EmptySample / UndefinedMoment / InvalidParameter / InsufficientCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `family`, `parameters`, `x`, `operation`, `exactness`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Exact descriptive results and distribution domains (NotRun). For eligible [1,3,5] of the same unit, mean and median are 3, sample variance 4 and population variance 8/3, with the latter superscript unit and exactness/status represented. An empty series is undefined. A Bernoulli p outside [0,1] is rejected rather than clipped. An approximate tail result cannot claim exact completeness or accuracy. For this module, compare closure over `beta.rs`, `burr.rs`, `cauchy.rs`, `chi_squared.rs`, `exponential.rs`, `fisher_f.rs`, `gamma.rs`, `generalized_extreme_value.rs`, `generalized_pareto.rs`, `gompertz.rs`, `gumbel.rs`, `inverse_gamma.rs`, `inverse_gaussian.rs`, `laplace.rs`, `logistic.rs`, `lognormal.rs`, `normal.rs`, `pareto.rs`, `rayleigh.rs`, `student_t.rs`, `triangular.rs`, `uniform.rs`, `weibull.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
