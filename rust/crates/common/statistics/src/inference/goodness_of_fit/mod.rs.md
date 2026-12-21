<!-- Src Inference Goodness Of Fit interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anderson_darling.rs`, `chi_squared_fit.rs`, `jarque_bera.rs`, `kolmogorov_smirnov.rs`, `shapiro_wilk.rs`. The pinned owner design declares `src/inference/goodness_of_fit/mod.rs` at line 804.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`anderson_darling`, `chi_squared_fit`, `jarque_bera`, `kolmogorov_smirnov`, `shapiro_wilk`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `anderson_darling.rs`, `chi_squared_fit.rs`, `jarque_bera.rs`, `kolmogorov_smirnov.rs`, `shapiro_wilk.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified observations and null model
   ↓
Src Inference Goodness Of Fit interface composition
   ↓
Fit-test results
~~~

# Scalability

No semantic limit is imposed on legitimate inference/goodness of fit data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `test_ref`, `dataset_ref`, `null_ref`, `score`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Dependence, designed inference and qualifications (NotRun). Given a qualified approved paired synthetic sample with one missing counterpart, disclose three complete pairs out of four and preserve the original sample. Report applicable tie/degree-of-freedom method and uncertainty rather than assuming complete coverage or claiming a causal effect. A p-value is not probability the null is true. For this module, compare closure over `anderson_darling.rs`, `chi_squared_fit.rs`, `jarque_bera.rs`, `kolmogorov_smirnov.rs`, `shapiro_wilk.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
