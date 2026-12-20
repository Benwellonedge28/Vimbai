<!-- Src Dependence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `correlation_matrix.rs`, `covariance.rs`, `covariance_matrix.rs`, `cross_correlation.rs`, `distance_correlation.rs`, `kendall.rs`, `partial_correlation.rs`, `pearson.rs`, `spearman.rs`, `tail_dependence.rs`. The pinned owner design declares `src/dependence/mod.rs` at line 703.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`correlation_matrix`, `covariance`, `covariance_matrix`, `cross_correlation`, `distance_correlation`, `kendall`, `partial_correlation`, `pearson`, `spearman`, `tail_dependence`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `correlation_matrix.rs`, `covariance.rs`, `covariance_matrix.rs`, `cross_correlation.rs`, `distance_correlation.rs`, `kendall.rs`, `partial_correlation.rs`, `pearson.rs`, `spearman.rs`, `tail_dependence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Aligned qualified feature samples
   ↓
Src Dependence interface composition
   ↓
Dependence statistics
~~~

# Scalability

No semantic limit is imposed on legitimate dependence data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `x`, `y`, `missing_policy`, `estimate`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Dependence, designed inference and qualifications (NotRun). Given a qualified approved paired synthetic sample with one missing counterpart, disclose three complete pairs out of four and preserve the original sample. Report applicable tie/degree-of-freedom method and uncertainty rather than assuming complete coverage or claiming a causal effect. A p-value is not probability the null is true. For this module, compare closure over `correlation_matrix.rs`, `covariance.rs`, `covariance_matrix.rs`, `cross_correlation.rs`, `distance_correlation.rs`, `kendall.rs`, `partial_correlation.rs`, `pearson.rs`, `spearman.rs`, `tail_dependence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
