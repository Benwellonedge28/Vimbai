<!-- Jackknife in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the jackknife rule and qualification boundary within resampling. The pinned owner design declares `src/resampling/jackknife.rs` at line 826.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use declared deletion unit and qualified statistic. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For deletion unit one row in [2,4,6], leave-one-out means are 5,4,3 and average 4. Retain which row was omitted for each value.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Jackknife in statistics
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

**Proposed; NotRun.** For deletion unit one row in [2,4,6], leave-one-out means are 5,4,3 and average 4. Retain which row was omitted for each value.
