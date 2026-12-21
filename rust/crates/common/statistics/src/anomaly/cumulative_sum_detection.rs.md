<!-- Cumulative sum detection in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the cumulative sum detection rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/cumulative_sum_detection.rs` at line 1151.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use pinned reference and reset/threshold policy. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. With target 5 and one-sided positive CUSUM using zero allowance, measurements 5,6,7 accumulate 0,1,3; threshold 2 first triggers at third reading.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Cumulative sum detection in statistics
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

**Proposed; NotRun.** With target 5 and one-sided positive CUSUM using zero allowance, measurements 5,6,7 accumulate 0,1,3; threshold 2 first triggers at third reading.
