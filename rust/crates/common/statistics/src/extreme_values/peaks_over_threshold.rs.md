<!-- Peaks over threshold scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the peaks over threshold contract for Statistics `extreme_values`. The pinned owner design declares `src/extreme_values/peaks_over_threshold.rs` at line 1110.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Pin selection threshold, declustering and scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified aggregate financial tails
   ↓
Peaks over threshold scoped evidence
   ↓
Tail statistical results
~~~

# Scalability

No semantic limit is imposed on legitimate extreme values data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `threshold`, `horizon`, `tail`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** With explicit strict threshold 5, observations 4, 5, 6 yield one exceedance and excess 1. An inclusive configuration, if supported, is a separate edition and leaves exact-threshold handling explicit.
