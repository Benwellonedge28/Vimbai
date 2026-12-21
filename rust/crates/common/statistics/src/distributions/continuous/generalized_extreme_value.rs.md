<!-- Statistics generalized extreme value contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the generalized extreme value contract for Statistics `distributions/continuous`. Planned Rust target `src/distributions/continuous/generalized_extreme_value.rs`. The pinned Statistics design declares it at source line 635; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Treat shape-dependent support and limiting case explicitly. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved numeric distribution parameters
   ↓
Statistics generalized extreme value contract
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

**Proposed; NotRun.** **Exact descriptive results and distribution domains (NotRun).** For eligible [1,3,5] of the same unit, mean and median are 3, sample variance 4 and population variance 8/3, with the latter superscript unit and exactness/status represented. An empty series is undefined. A Bernoulli p outside [0,1] is rejected rather than clipped. An approximate tail result cannot claim exact completeness or accuracy. Verify the generalized extreme value result tracks its own scoped evidence; an unavailable owner result stays unresolved.
