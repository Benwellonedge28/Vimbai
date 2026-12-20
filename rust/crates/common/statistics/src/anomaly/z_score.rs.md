<!-- Z score in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the z score rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/z_score.rs` at line 1145.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require compatible nonzero baseline spread and period. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For x=2, given mean 4 and scale 2, return -1; zero scale cannot produce qualified score.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Z score in statistics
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

**Proposed; NotRun.** For x=2, given mean 4 and scale 2, return -1; zero scale cannot produce qualified score.
