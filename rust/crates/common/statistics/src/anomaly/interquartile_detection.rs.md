<!-- Interquartile detection in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the interquartile detection rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/interquartile_detection.rs` at line 1147.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Pin quantile conventions and fences. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For Q1=2 and Q3=6 with multiplier 1.5, upper fence is 12. Value 13 lies outside; boundary 12 follows configured inclusive rule.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Interquartile detection in statistics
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

**Proposed; NotRun.** For Q1=2 and Q3=6 with multiplier 1.5, upper fence is 12. Value 13 lies outside; boundary 12 follows configured inclusive rule.
