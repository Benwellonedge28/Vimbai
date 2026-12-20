<!-- Anomaly threshold in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the anomaly threshold rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/anomaly_threshold.rs` at line 1144.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Set approved known-at cutoff and comparison boundaries. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. With strict greater-than threshold 3, exactly 3 does not trigger and 3.1 does. Record comparison policy, not implied cause.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Anomaly threshold in statistics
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

**Proposed; NotRun.** With strict greater-than threshold 3, exactly 3 does not trigger and 3.1 does. Record comparison policy, not implied cause.
