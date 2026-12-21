<!-- Src Descriptive Order Statistics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `decile.rs`, `percentile.rs`, `quantile.rs`, `quantile_method.rs`, `quartile.rs`, `rank.rs`, `weighted_quantile.rs`. The pinned owner design declares `src/descriptive/order_statistics/mod.rs` at line 574.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`decile`, `percentile`, `quantile`, `quantile_method`, `quartile`, `rank`, `weighted_quantile`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `decile.rs`, `percentile.rs`, `quantile.rs`, `quantile_method.rs`, `quartile.rs`, `rank.rs`, `weighted_quantile.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified sample and sorted references
   ↓
Src Descriptive Order Statistics interface composition
   ↓
Rank and quantile statistics
~~~

# Scalability

No semantic limit is imposed on legitimate descriptive/order statistics data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by dataset edition, approved weighting/rank rule and stable observation tie order. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use approved statistical numerical libraries, bounded streaming reductions, and no lossy or unsupported fallback.

# Errors

Use typed EmptySample / UndefinedMoment / InvalidParameter / InsufficientCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `probability`, `method`, `tie_rule`, `value`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Exact descriptive results and distribution domains (NotRun). For eligible [1,3,5] of the same unit, mean and median are 3, sample variance 4 and population variance 8/3, with the latter superscript unit and exactness/status represented. An empty series is undefined. A Bernoulli p outside [0,1] is rejected rather than clipped. An approximate tail result cannot claim exact completeness or accuracy. For this module, compare closure over `decile.rs`, `percentile.rs`, `quantile.rs`, `quantile_method.rs`, `quartile.rs`, `rank.rs`, `weighted_quantile.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
