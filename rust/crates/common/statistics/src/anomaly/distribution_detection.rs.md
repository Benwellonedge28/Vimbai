<!-- Distribution detection in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the distribution detection rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/distribution_detection.rs` at line 1149.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require declared comparison distributions and sample coverage. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Comparing empirical samples [0,0,1,1] and [0,0,0,0], cumulative probabilities at zero differ by 0.5, not zero. Preserve sample coverage and chosen distance.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Distribution detection in statistics
   ↓
Qualified arithmetic or statistical outcome and separate evidence
~~~

# Scalability

Bound working resources and preserve exact or already qualified output, without arbitrary cardinality caps.

# Determinism

Freeze complete input, method, edition, units and declared rounding, ordering or approximation policy.

# Resource safety

Use safe Rust and checked numeric operations; incomplete or approximate outcomes remain visibly qualified.

# Errors

Distinguish InvalidInput, MissingBasis, IncompatibleEdition, CapacityExceeded and Incomplete rather than substituting defaults.

# Serialization

Carry exact or approximate numbers, method edition, input basis, status and diagnostics separately.

# Testing

**Proposed; NotRun.** Comparing empirical samples [0,0,1,1] and [0,0,0,0], cumulative probabilities at zero differ by 0.5, not zero. Preserve sample coverage and chosen distance.
