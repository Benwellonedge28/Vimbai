<!-- Src Causal Inference interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `causal_assumptions.rs`, `confounding.rs`, `difference_in_differences.rs`, `inverse_probability_weighting.rs`, `matching.rs`, `propensity_score.rs`. The pinned owner design declares `src/causal_inference/mod.rs` at line 1177.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`causal_assumptions`, `confounding`, `difference_in_differences`, `instrumental_variables`, `inverse_probability_weighting`, `matching`, `propensity_score`, `regression_discontinuity`, `sensitivity_to_confounding`, `treatment_effect`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `causal_assumptions.rs`, `confounding.rs`, `difference_in_differences.rs`, `inverse_probability_weighting.rs`, `matching.rs`, `propensity_score.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved hypothetical or business study datasets
   ↓
Src Causal Inference interface composition
   ↓
Causal estimates with limitations
~~~

# Scalability

No semantic limit is imposed on legitimate causal inference data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `design_ref`, `estimand`, `assumptions`, `coverage`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Dependence, designed inference and qualifications (NotRun). Given a qualified approved paired synthetic sample with one missing counterpart, disclose three complete pairs out of four and preserve the original sample. Report applicable tie/degree-of-freedom method and uncertainty rather than assuming complete coverage or claiming a causal effect. A p-value is not probability the null is true. For this module, compare closure over `causal_assumptions.rs`, `confounding.rs`, `difference_in_differences.rs`, `inverse_probability_weighting.rs`, `matching.rs`, `propensity_score.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
