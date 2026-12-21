<!-- Anomaly score in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the anomaly score rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/anomaly_score.rs` at line 1143.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Calibrate on approved data and preserve unsupported values. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Under supplied mean 10 and scale 2, value 16 has z score 3. Missing scale is an unqualified score rather than zero.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Anomaly score in statistics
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

**Proposed; NotRun.** Under supplied mean 10 and scale 2, value 16 has z score 3. Missing scale is an unqualified score rather than zero.
